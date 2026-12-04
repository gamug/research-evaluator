//! Migration 006: the table of stored change reports (FR-027, adr-020).

use research_evaluator_lib::config::projects::{clone_project, create_project, delete_project};
use research_evaluator_lib::config::store::Store;
use rusqlite::Connection;

fn version(path: &std::path::Path) -> i32 {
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
             VALUES (?1, ?2, '{}', '{}')",
            rusqlite::params![project, hash],
        )
        .unwrap();
    connection.last_insert_rowid()
}

fn count(path: &std::path::Path) -> i64 {
    Connection::open(path)
        .unwrap()
        .query_row("SELECT COUNT(*) FROM comparison_reports", [], |row| {
            row.get(0)
        })
        .unwrap()
}

#[test]
fn migration_006_applies_once_and_keeps_what_was_there() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("settings.db");
    {
        // A database at version 5, as the previous release left it, with a revision in it. The
        // vector table needs the extension, which opening the store registers.
        Store::open_with_migrations(
            &path,
            &[
                (1, include_str!("../migrations/001_settings.sql")),
                (2, include_str!("../migrations/002_evaluations.sql")),
                (3, include_str!("../migrations/003_projects.sql")),
                (4, include_str!("../migrations/004_revision_text.sql")),
                (5, include_str!("../migrations/005_vectors.sql")),
            ],
        )
        .unwrap();
        let connection = Connection::open(&path).unwrap();
        connection
            .execute("INSERT INTO projects (name) VALUES ('Thesis')", [])
            .unwrap();
    }
    assert_eq!(version(&path), 5);
    let revision = add_revision(&path, 1, "a");
    let store = Store::open(&path).unwrap();
    assert_eq!(version(&path), 9);
    assert_eq!(count(&path), 0);
    // What was there is still there.
    let revisions: i64 = Connection::open(&path)
        .unwrap()
        .query_row(
            "SELECT COUNT(*) FROM revisions WHERE id = ?1",
            [revision],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(revisions, 1);
    drop(store);
    Store::open(&path).unwrap();
    assert_eq!(version(&path), 9);
}

#[test]
fn a_pair_has_one_report_per_section() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("settings.db");
    let store = Store::open(&path).unwrap();
    let project = create_project(&store, "Thesis").unwrap();
    let (a, b) = (
        add_revision(&path, project, "a"),
        add_revision(&path, project, "b"),
    );
    let connection = Connection::open(&path).unwrap();
    connection
        .pragma_update(None, "foreign_keys", true)
        .unwrap();
    let insert = |section: &str| {
        connection.execute(
            "INSERT INTO comparison_reports (revision_a, revision_b, section, report) VALUES (?1, ?2, ?3, '{}')",
            rusqlite::params![a, b, section],
        )
    };
    insert("problem").unwrap();
    insert("results").unwrap();
    assert!(
        insert("problem").is_err(),
        "a section has one report per pair"
    );
    // A report needs both revisions to exist.
    assert!(connection
        .execute(
            "INSERT INTO comparison_reports (revision_a, revision_b, section, report) VALUES (?1, 9999, 'x', '{}')",
            [a],
        )
        .is_err());
}

#[test]
fn a_cloned_project_starts_with_no_reports_and_the_original_keeps_its_own() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("settings.db");
    let store = Store::open(&path).unwrap();
    let project = create_project(&store, "Thesis").unwrap();
    let (a, b) = (
        add_revision(&path, project, "a"),
        add_revision(&path, project, "b"),
    );
    Connection::open(&path)
        .unwrap()
        .execute(
            "INSERT INTO comparison_reports (revision_a, revision_b, section, report) VALUES (?1, ?2, 'problem', '{}')",
            rusqlite::params![a, b],
        )
        .unwrap();
    let copy = clone_project(&store, project, "Copy").unwrap();
    assert_eq!(count(&path), 1, "the clone added none");
    delete_project(&store, copy).unwrap();
    assert_eq!(
        count(&path),
        1,
        "deleting the clone does not touch the original's reports"
    );
    delete_project(&store, project).unwrap();
    assert_eq!(count(&path), 0);
}
