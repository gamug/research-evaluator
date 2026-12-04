//! Migration 004 and the chunk store: the text of a revision, kept in pieces (adr-017).

use research_evaluator_lib::config::projects::{create_project, delete_revision};
use research_evaluator_lib::config::revision_text::{
    index_state, read_chunks, section_text, section_texts, set_index_state, write_chunks,
    IndexState, NewChunk,
};
use research_evaluator_lib::config::store::Store;
use rusqlite::Connection;

fn user_version(path: &std::path::Path) -> i32 {
    Connection::open(path)
        .unwrap()
        .query_row("PRAGMA user_version", [], |row| row.get(0))
        .unwrap()
}

fn add_revision(path: &std::path::Path, project: i64, hash: &str) -> i64 {
    let connection = Connection::open(path).unwrap();
    connection
        .execute(
            "INSERT INTO revisions (project_id, content_hash, section_hashes, payload)
             VALUES (?1, ?2, '{}', '{\"kept\":true}')",
            rusqlite::params![project, hash],
        )
        .unwrap();
    connection.last_insert_rowid()
}

fn setup() -> (tempfile::TempDir, std::path::PathBuf, Store, i64) {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("settings.db");
    let store = Store::open(&path).unwrap();
    let project = create_project(&store, "Thesis").unwrap();
    (dir, path, store, project)
}

/// A database made by the previous release: migrations 1 to 3, with a revision in it.
fn version_three_database(path: &std::path::Path) -> i64 {
    let connection = Connection::open(path).unwrap();
    for sql in [
        include_str!("../migrations/001_settings.sql"),
        include_str!("../migrations/002_evaluations.sql"),
        include_str!("../migrations/003_projects.sql"),
    ] {
        connection.execute_batch(sql).unwrap();
    }
    connection
        .execute("INSERT INTO projects (id, name) VALUES (1, 'Thesis')", [])
        .unwrap();
    connection
        .execute(
            "INSERT INTO revisions (project_id, content_hash, section_hashes, payload)
             VALUES (1, 'abc', '{}', '{\"kept\":true}')",
            [],
        )
        .unwrap();
    let id = connection.last_insert_rowid();
    connection.pragma_update(None, "user_version", 3).unwrap();
    id
}

#[test]
fn migration_004_applies_once_on_an_existing_database() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("settings.db");
    version_three_database(&path);
    let store = Store::open(&path).unwrap();
    assert_eq!(user_version(&path), 7);
    let tables = store.table_names().unwrap();
    assert!(tables.contains(&"revision_chunks".to_owned()));
    assert!(tables.contains(&"revision_index".to_owned()));
    // CREATE TABLE has no IF NOT EXISTS, so a second run would fail.
    drop(store);
    Store::open(&path).unwrap();
    assert_eq!(user_version(&path), 7);
}

#[test]
fn existing_revisions_are_untouched() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("settings.db");
    let id = version_three_database(&path);
    let store = Store::open(&path).unwrap();
    let payload: String = Connection::open(&path)
        .unwrap()
        .query_row("SELECT payload FROM revisions WHERE id = ?1", [id], |row| {
            row.get(0)
        })
        .unwrap();
    assert_eq!(payload, "{\"kept\":true}");
    // An old revision has no text and no index row: its state is "none".
    assert_eq!(index_state(&store, id).unwrap().state, IndexState::None);
    assert!(read_chunks(&store, id).unwrap().is_empty());
}

#[test]
fn deleting_a_revision_removes_its_chunks_and_index_row() {
    let (_dir, path, store, project) = setup();
    let doomed = add_revision(&path, project, "a");
    let kept = add_revision(&path, project, "b");
    for revision in [doomed, kept] {
        write_chunks(
            &store,
            revision,
            &[NewChunk {
                section: "problem",
                text: "Some text.",
            }],
        )
        .unwrap();
        set_index_state(&store, revision, IndexState::Ready, Some("fake"), None).unwrap();
    }
    delete_revision(&store, doomed).unwrap();
    assert!(read_chunks(&store, doomed).unwrap().is_empty());
    assert_eq!(index_state(&store, doomed).unwrap().state, IndexState::None);
    assert_eq!(read_chunks(&store, kept).unwrap().len(), 1);
    assert_eq!(index_state(&store, kept).unwrap().state, IndexState::Ready);
}

#[test]
fn a_section_text_is_its_chunks_joined_in_order() {
    let (_dir, path, store, project) = setup();
    let revision = add_revision(&path, project, "a");
    write_chunks(
        &store,
        revision,
        &[
            NewChunk {
                section: "problem",
                text: "First paragraph.",
            },
            NewChunk {
                section: "problem",
                text: "Second paragraph.",
            },
            NewChunk {
                section: "methodology",
                text: "We measured.",
            },
        ],
    )
    .unwrap();
    assert_eq!(
        section_text(&store, revision, "problem")
            .unwrap()
            .as_deref(),
        Some("First paragraph.\n\nSecond paragraph.")
    );
    assert_eq!(
        section_text(&store, revision, "methodology")
            .unwrap()
            .as_deref(),
        Some("We measured.")
    );
    assert_eq!(section_text(&store, revision, "results").unwrap(), None);
    let chunks = read_chunks(&store, revision).unwrap();
    assert_eq!(
        chunks.iter().map(|c| c.ordinal).collect::<Vec<_>>(),
        [0, 1, 2]
    );
}

#[test]
fn chunks_are_written_in_one_transaction() {
    let (_dir, path, store, project) = setup();
    let revision = add_revision(&path, project, "a");
    write_chunks(
        &store,
        revision,
        &[NewChunk {
            section: "problem",
            text: "Old text.",
        }],
    )
    .unwrap();
    // A trigger aborts the second insert, as a failing disk would.
    Connection::open(&path)
        .unwrap()
        .execute_batch(
            "CREATE TRIGGER stop_second BEFORE INSERT ON revision_chunks
             WHEN NEW.ordinal = 1 BEGIN SELECT RAISE(ABORT, 'disk full'); END;",
        )
        .unwrap();
    let result = write_chunks(
        &store,
        revision,
        &[
            NewChunk {
                section: "problem",
                text: "New one.",
            },
            NewChunk {
                section: "problem",
                text: "New two.",
            },
        ],
    );
    assert!(result.is_err());
    // Nothing of the failed write remains, and the earlier chunks are still there.
    let texts: Vec<String> = read_chunks(&store, revision)
        .unwrap()
        .into_iter()
        .map(|c| c.text)
        .collect();
    assert_eq!(texts, ["Old text."]);
    // A revision that does not exist is refused and leaves nothing behind.
    assert!(write_chunks(
        &store,
        9999,
        &[NewChunk {
            section: "problem",
            text: "x"
        }]
    )
    .is_err());
}

#[test]
fn the_text_of_a_revision_is_read_by_section_in_one_pass() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("settings.db");
    let store = Store::open(&path).unwrap();
    let project = create_project(&store, "Thesis").unwrap();
    let revision = add_revision(&path, project, "a");
    write_chunks(
        &store,
        revision,
        &[
            NewChunk {
                section: "problem",
                text: "One.",
            },
            NewChunk {
                section: "problem",
                text: "Two.",
            },
            NewChunk {
                section: "results",
                text: "Three.",
            },
        ],
    )
    .unwrap();
    let texts = section_texts(&store, revision).unwrap();
    assert_eq!(texts.len(), 2);
    assert_eq!(
        texts["problem"],
        "One.

Two."
    );
    assert_eq!(texts["results"], "Three.");
    // The same text `section_text` gives for one section.
    assert_eq!(
        section_text(&store, revision, "problem")
            .unwrap()
            .as_deref(),
        Some(texts["problem"].as_str())
    );
    // A revision with no text has no sections.
    let empty = add_revision(&path, project, "b");
    assert!(section_texts(&store, empty).unwrap().is_empty());
}
