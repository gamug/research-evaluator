//! Migration 009: a revision may have several chats (FR-034). The messages a database already
//! holds are moved into one chat per revision, in the same order and with the same dates.

use research_evaluator_lib::config::chats::first_chat;
use research_evaluator_lib::config::rag::chat_history;
use research_evaluator_lib::config::store::Store;
use rusqlite::Connection;

const UP_TO_8: &[(i32, &str)] = &[
    (1, include_str!("../migrations/001_settings.sql")),
    (2, include_str!("../migrations/002_evaluations.sql")),
    (3, include_str!("../migrations/003_projects.sql")),
    (4, include_str!("../migrations/004_revision_text.sql")),
    (5, include_str!("../migrations/005_vectors.sql")),
    (6, include_str!("../migrations/006_comparison_reports.sql")),
    (7, include_str!("../migrations/007_chat.sql")),
    (
        8,
        include_str!("../migrations/008_revisions_without_project.sql"),
    ),
];

fn version(path: &std::path::Path) -> i32 {
    Connection::open(path)
        .unwrap()
        .query_row("PRAGMA user_version", [], |row| row.get(0))
        .unwrap()
}

/// A database as the previous release left it (schema 8): three revisions, two with messages
/// (interleaved in time) and one with none. Returns the path and the three revision ids.
fn version_8_database(dir: &tempfile::TempDir) -> (std::path::PathBuf, [i64; 3]) {
    let path = dir.path().join("settings.db");
    Store::open_with_migrations(&path, UP_TO_8).unwrap();
    let connection = Connection::open(&path).unwrap();
    let mut ids = [0_i64; 3];
    for (slot, hash) in ids.iter_mut().zip(["a", "b", "c"]) {
        connection
            .execute(
                "INSERT INTO revisions (project_id, content_hash, section_hashes, payload)
                 VALUES (NULL, ?1, '{}', '{}')",
                [hash],
            )
            .unwrap();
        *slot = connection.last_insert_rowid();
    }
    let [first, second, _] = ids;
    for (revision, role, content, at) in [
        (first, "user", "q1", "2026-01-01T10:00:00Z"),
        (second, "user", "other", "2026-01-02T09:00:00Z"),
        (first, "assistant", "a1", "2026-01-01T10:00:05Z"),
        (first, "user", "q2", "2026-01-03T08:00:00Z"),
    ] {
        connection
            .execute(
                "INSERT INTO chat_messages (revision_id, role, content, created_at)
                 VALUES (?1, ?2, ?3, ?4)",
                rusqlite::params![revision, role, content, at],
            )
            .unwrap();
    }
    (path, ids)
}

#[test]
fn a_database_made_by_version_8_keeps_every_message_in_one_chat_per_revision() {
    let dir = tempfile::tempdir().unwrap();
    let (path, [first, second, empty]) = version_8_database(&dir);
    assert_eq!(version(&path), 8);

    let store = Store::open(&path).unwrap();
    assert_eq!(version(&path), 9);

    let chats: i64 = Connection::open(&path)
        .unwrap()
        .query_row("SELECT COUNT(*) FROM chats", [], |r| r.get(0))
        .unwrap();
    assert_eq!(
        chats, 2,
        "only a revision with messages gets a chat from the migration"
    );

    let first_chat_id = first_chat(&store, first).unwrap();
    let messages = chat_history(&store, first_chat_id).unwrap();
    let seen: Vec<_> = messages
        .iter()
        .map(|m| (m.content.as_str(), m.created_at.as_str()))
        .collect();
    assert_eq!(
        seen,
        vec![
            ("q1", "2026-01-01T10:00:00Z"),
            ("a1", "2026-01-01T10:00:05Z"),
            ("q2", "2026-01-03T08:00:00Z"),
        ]
    );
    assert!(messages
        .iter()
        .all(|m| m.chat_id == first_chat_id && m.reply_to_id.is_none()));

    let second_chat_id = first_chat(&store, second).unwrap();
    assert_ne!(second_chat_id, first_chat_id);
    assert_eq!(chat_history(&store, second_chat_id).unwrap().len(), 1);

    // A revision with no messages gets its chat when it is first read, once.
    let before = first_chat(&store, empty).unwrap();
    assert_eq!(first_chat(&store, empty).unwrap(), before);
    assert!(chat_history(&store, before).unwrap().is_empty());
}

#[test]
fn the_chats_get_their_summary_columns_empty() {
    let dir = tempfile::tempdir().unwrap();
    let (path, [first, ..]) = version_8_database(&dir);
    let store = Store::open(&path).unwrap();
    let chat = first_chat(&store, first).unwrap();
    let (name, auto, summary, upto): (String, i64, String, i64) = Connection::open(&path)
        .unwrap()
        .query_row(
            "SELECT name, auto_named, summary, summarised_up_to FROM chats WHERE id = ?1",
            [chat],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)),
        )
        .unwrap();
    assert_eq!(
        (name.as_str(), auto, summary.as_str(), upto),
        ("Chat 1", 0, "", 0)
    );
}

#[test]
fn the_first_chat_of_a_revision_that_does_not_exist_is_an_error() {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::open(&dir.path().join("settings.db")).unwrap();
    assert!(first_chat(&store, 9999).is_err());
    let chats: i64 = Connection::open(dir.path().join("settings.db"))
        .unwrap()
        .query_row("SELECT COUNT(*) FROM chats", [], |r| r.get(0))
        .unwrap();
    assert_eq!(chats, 0, "a failed read leaves no chat behind");
}

#[test]
fn deleting_a_quoted_message_keeps_the_reply_and_deleting_a_chat_deletes_its_messages() {
    let dir = tempfile::tempdir().unwrap();
    let (path, [first, ..]) = version_8_database(&dir);
    let store = Store::open(&path).unwrap();
    let chat = first_chat(&store, first).unwrap();
    let connection = Connection::open(&path).unwrap();
    connection
        .pragma_update(None, "foreign_keys", true)
        .unwrap();
    let ids: Vec<i64> = chat_history(&store, chat)
        .unwrap()
        .iter()
        .map(|m| m.id)
        .collect();
    connection
        .execute(
            "UPDATE chat_messages SET reply_to_id = ?1 WHERE id = ?2",
            rusqlite::params![ids[0], ids[2]],
        )
        .unwrap();

    connection
        .execute("DELETE FROM chat_messages WHERE id = ?1", [ids[0]])
        .unwrap();
    let reply = chat_history(&store, chat)
        .unwrap()
        .into_iter()
        .find(|m| m.id == ids[2])
        .expect("the reply stays");
    assert_eq!(reply.reply_to_id, None);

    connection
        .execute("DELETE FROM chats WHERE id = ?1", [chat])
        .unwrap();
    assert!(chat_history(&store, chat).unwrap().is_empty());
    let left: i64 = connection
        .query_row(
            "SELECT COUNT(*) FROM chat_messages WHERE revision_id = ?1",
            [first],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(left, 0);
}
