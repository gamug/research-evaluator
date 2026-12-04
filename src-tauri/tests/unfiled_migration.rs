//! Migration 008: a revision may belong to no project (FR-032, adr-021). SQLite cannot drop a
//! NOT NULL in place, so the table is rebuilt; with foreign keys on, dropping the old table would
//! delete everything that points at it, so the migration runs with them off and checks them.

use research_evaluator_lib::config::projects::delete_project;
use research_evaluator_lib::config::store::Store;
use rusqlite::Connection;

const UP_TO_7: &[(i32, &str)] = &[
    (1, include_str!("../migrations/001_settings.sql")),
    (2, include_str!("../migrations/002_evaluations.sql")),
    (3, include_str!("../migrations/003_projects.sql")),
    (4, include_str!("../migrations/004_revision_text.sql")),
    (5, include_str!("../migrations/005_vectors.sql")),
    (6, include_str!("../migrations/006_comparison_reports.sql")),
    (7, include_str!("../migrations/007_chat.sql")),
];

fn version(path: &std::path::Path) -> i32 {
    Connection::open(path)
        .unwrap()
        .query_row("PRAGMA user_version", [], |row| row.get(0))
        .unwrap()
}

fn count(path: &std::path::Path, table: &str) -> i64 {
    Connection::open(path)
        .unwrap()
        .query_row(&format!("SELECT COUNT(*) FROM {table}"), [], |row| {
            row.get(0)
        })
        .unwrap()
}

/// A database as the previous release left it (schema 7), with a row in every table that points at
/// `revisions`. Returns the path and the ids of the two revisions.
fn version_7_database(dir: &tempfile::TempDir) -> (std::path::PathBuf, [i64; 2]) {
    let path = dir.path().join("settings.db");
    // Opening a store registers the vector extension, which the vector table needs.
    Store::open_with_migrations(&path, UP_TO_7).unwrap();
    let connection = Connection::open(&path).unwrap();
    connection
        .execute("INSERT INTO projects (name) VALUES ('Thesis')", [])
        .unwrap();
    let mut ids = [0_i64; 2];
    for (slot, hash) in ids.iter_mut().zip(["a", "b"]) {
        connection
            .execute(
                "INSERT INTO revisions
                   (project_id, label, file_name, content_hash, section_hashes, overall, payload)
                 VALUES (1, ?1, 'thesis.docx', ?1, '{\"problem\":\"h\"}', 3.5, '{\"x\":1}')",
                [hash],
            )
            .unwrap();
        *slot = connection.last_insert_rowid();
    }
    let [first, second] = ids;
    connection
        .execute(
            "INSERT INTO revision_chunks (revision_id, ordinal, section, text)
             VALUES (?1, 0, 'problem', 'one'), (?1, 1, 'problem', 'two')",
            [first],
        )
        .unwrap();
    let chunk: i64 = connection
        .query_row("SELECT id FROM revision_chunks LIMIT 1", [], |r| r.get(0))
        .unwrap();
    let embedding: Vec<u8> = std::iter::repeat_n(1.0_f32, 384)
        .flat_map(f32::to_le_bytes)
        .collect();
    connection
        .execute(
            "INSERT INTO chunk_vectors (chunk_id, revision_id, embedding) VALUES (?1, ?2, ?3)",
            rusqlite::params![chunk, first, embedding],
        )
        .unwrap();
    connection
        .execute(
            "INSERT INTO revision_index (revision_id, state) VALUES (?1, 'ready')",
            [first],
        )
        .unwrap();
    connection
        .execute(
            "INSERT INTO comparison_reports (revision_a, revision_b, section, report)
             VALUES (?1, ?2, 'problem', '{}')",
            [first, second],
        )
        .unwrap();
    connection
        .execute(
            "INSERT INTO chat_messages (revision_id, role, content) VALUES (?1, 'user', 'hi')",
            [first],
        )
        .unwrap();
    (path, ids)
}

#[test]
fn a_version_7_database_keeps_every_row_through_the_upgrade() {
    let dir = tempfile::tempdir().unwrap();
    let (path, ids) = version_7_database(&dir);
    assert_eq!(version(&path), 7);

    let store = Store::open(&path).unwrap();
    drop(store);

    assert_eq!(version(&path), 9);
    for (table, rows) in [
        ("projects", 1),
        ("revisions", 2),
        ("revision_chunks", 2),
        ("chunk_vectors", 1),
        ("revision_index", 1),
        ("comparison_reports", 1),
        ("chat_messages", 1),
    ] {
        assert_eq!(count(&path, table), rows, "{table}");
    }
    let connection = Connection::open(&path).unwrap();
    let kept: Vec<(i64, i64, String, String, f64, String)> = connection
        .prepare(
            "SELECT id, project_id, label, section_hashes, overall, payload
             FROM revisions ORDER BY id",
        )
        .unwrap()
        .query_map([], |row| {
            Ok((
                row.get(0)?,
                row.get(1)?,
                row.get(2)?,
                row.get(3)?,
                row.get(4)?,
                row.get(5)?,
            ))
        })
        .unwrap()
        .map(Result::unwrap)
        .collect();
    assert_eq!(
        kept.iter().map(|row| row.0).collect::<Vec<_>>(),
        ids.to_vec()
    );
    assert!(kept.iter().all(|row| row.1 == 1 && row.4 == 3.5));
    assert_eq!(kept[0].2, "a");
    assert_eq!(kept[0].3, "{\"problem\":\"h\"}");
    assert_eq!(kept[0].5, "{\"x\":1}");
    // The children still point at the same revision ids.
    let report: (i64, i64) = connection
        .query_row(
            "SELECT revision_a, revision_b FROM comparison_reports",
            [],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .unwrap();
    assert_eq!(report, (ids[0], ids[1]));
    let violations: i64 = connection
        .query_row("SELECT COUNT(*) FROM pragma_foreign_key_check", [], |r| {
            r.get(0)
        })
        .unwrap();
    assert_eq!(violations, 0);
}

#[test]
fn a_revision_can_be_stored_without_a_project_after_the_upgrade() {
    let dir = tempfile::tempdir().unwrap();
    let (path, _) = version_7_database(&dir);
    Store::open(&path).unwrap();
    let connection = Connection::open(&path).unwrap();
    connection
        .execute(
            "INSERT INTO revisions (project_id, content_hash, section_hashes, payload)
             VALUES (NULL, 'loose', '{}', '{}')",
            [],
        )
        .unwrap();
    let unfiled: i64 = connection
        .query_row(
            "SELECT COUNT(*) FROM revisions WHERE project_id IS NULL",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(unfiled, 1);
}

#[test]
fn deleting_a_project_still_deletes_its_revisions_after_the_upgrade() {
    let dir = tempfile::tempdir().unwrap();
    let (path, _) = version_7_database(&dir);
    let store = Store::open(&path).unwrap();
    delete_project(&store, 1).unwrap();
    drop(store);
    assert_eq!(count(&path, "revisions"), 0);
    assert_eq!(count(&path, "revision_chunks"), 0);
    assert_eq!(count(&path, "chat_messages"), 0);
}

#[test]
fn the_index_on_project_and_content_survives_the_upgrade() {
    let dir = tempfile::tempdir().unwrap();
    let (path, _) = version_7_database(&dir);
    Store::open(&path).unwrap();
    let found: i64 = Connection::open(&path)
        .unwrap()
        .query_row(
            "SELECT COUNT(*) FROM sqlite_master
             WHERE type = 'index' AND name = 'revisions_project_content'",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(found, 1);
}

#[test]
fn a_fresh_database_is_at_version_8_and_project_id_may_be_null() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("settings.db");
    Store::open(&path).unwrap();
    assert_eq!(version(&path), 9);
    let not_null: i64 = Connection::open(&path)
        .unwrap()
        .query_row(
            "SELECT \"notnull\" FROM pragma_table_info('revisions') WHERE name = 'project_id'",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(not_null, 0);
}

#[test]
fn foreign_keys_are_on_again_after_the_migrations() {
    let dir = tempfile::tempdir().unwrap();
    let (path, _) = version_7_database(&dir);
    let store = Store::open(&path).unwrap();
    assert!(store.foreign_keys_enabled().unwrap());
}

#[test]
fn a_migration_that_breaks_a_foreign_key_is_not_committed() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("settings.db");
    Store::open_with_migrations(&path, UP_TO_7).unwrap();
    let mut with_a_bad_one: Vec<(i32, &str)> = UP_TO_7.to_vec();
    // An orphan row: the revision it points at does not exist.
    with_a_bad_one.push((
        8,
        "INSERT INTO chat_messages (revision_id, role, content) VALUES (9999, 'user', 'x');",
    ));
    let refused = Store::open_with_migrations(&path, &with_a_bad_one);
    assert!(refused.is_err());
    assert_eq!(version(&path), 7);
    assert_eq!(count(&path, "chat_messages"), 0);
}

#[test]
fn a_database_that_already_had_an_orphan_row_still_upgrades() {
    let dir = tempfile::tempdir().unwrap();
    let (path, _) = version_7_database(&dir);
    // A row that points at nothing, left by something other than this migration.
    let connection = Connection::open(&path).unwrap();
    connection
        .pragma_update(None, "foreign_keys", false)
        .unwrap();
    connection
        .execute(
            "INSERT INTO chat_messages (revision_id, role, content) VALUES (9999, 'user', 'old')",
            [],
        )
        .unwrap();
    drop(connection);
    Store::open(&path).unwrap();
    assert_eq!(version(&path), 9);
    assert_eq!(count(&path, "chat_messages"), 2);
}
