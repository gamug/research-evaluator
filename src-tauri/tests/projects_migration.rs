//! Migration 003: the `projects` and `revisions` tables (adr-016).

use research_evaluator_lib::config::store::Store;
use rusqlite::Connection;

fn user_version(path: &std::path::Path) -> i32 {
    Connection::open(path)
        .unwrap()
        .query_row("PRAGMA user_version", [], |row| row.get(0))
        .unwrap()
}

fn columns(path: &std::path::Path, table: &str) -> Vec<String> {
    let connection = Connection::open(path).unwrap();
    let mut statement = connection
        .prepare(&format!("PRAGMA table_info({table})"))
        .unwrap();
    statement
        .query_map([], |row| row.get::<_, String>(1))
        .unwrap()
        .map(Result::unwrap)
        .collect()
}

#[test]
fn migration_003_creates_both_tables() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("settings.db");
    Store::open(&path).unwrap();
    assert_eq!(
        columns(&path, "projects"),
        ["id", "name", "created_at", "cloned_from"]
    );
    assert_eq!(
        columns(&path, "revisions"),
        [
            "id",
            "project_id",
            "created_at",
            "label",
            "file_name",
            "content_hash",
            "section_hashes",
            "overall",
            "payload"
        ]
    );
}

#[test]
fn migration_runs_once_on_an_existing_database() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("settings.db");
    // A database made by the previous release: migrations 1 and 2 only, with data in it.
    {
        let connection = Connection::open(&path).unwrap();
        connection
            .execute_batch(include_str!("../migrations/001_settings.sql"))
            .unwrap();
        connection
            .execute_batch(include_str!("../migrations/002_evaluations.sql"))
            .unwrap();
        connection
            .execute(
                "INSERT INTO settings (key, value) VALUES ('consent_accepted', 'true')",
                [],
            )
            .unwrap();
        connection.pragma_update(None, "user_version", 2).unwrap();
    }
    let store = Store::open(&path).unwrap();
    assert_eq!(user_version(&path), 3);
    assert_eq!(store.get("consent_accepted"), Ok(Some("true".to_owned())));
    // Opening again must not run the migration again (CREATE TABLE has no IF NOT EXISTS).
    drop(store);
    Store::open(&path).unwrap();
    assert_eq!(user_version(&path), 3);
}

#[test]
fn the_store_enforces_foreign_keys() {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::open(&dir.path().join("settings.db")).unwrap();
    assert_eq!(store.foreign_keys_enabled(), Ok(true));
}

#[test]
fn deleting_a_project_removes_its_revisions() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("settings.db");
    Store::open(&path).unwrap();
    let connection = Connection::open(&path).unwrap();
    connection
        .pragma_update(None, "foreign_keys", true)
        .unwrap();
    connection
        .execute(
            "INSERT INTO projects (id, name) VALUES (1, 'Thesis'), (2, 'Other')",
            [],
        )
        .unwrap();
    for (project, hash) in [(1, "a"), (1, "b"), (2, "c")] {
        connection
            .execute(
                "INSERT INTO revisions (project_id, content_hash, section_hashes, payload)
                 VALUES (?1, ?2, '{}', '{}')",
                rusqlite::params![project, hash],
            )
            .unwrap();
    }
    connection
        .execute("DELETE FROM projects WHERE id = 1", [])
        .unwrap();
    let left: i64 = connection
        .query_row("SELECT COUNT(*) FROM revisions", [], |row| row.get(0))
        .unwrap();
    assert_eq!(left, 1);
    let owner: i64 = connection
        .query_row("SELECT project_id FROM revisions", [], |row| row.get(0))
        .unwrap();
    assert_eq!(owner, 2);
}

#[test]
fn a_project_name_must_be_unique() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("settings.db");
    Store::open(&path).unwrap();
    let connection = Connection::open(&path).unwrap();
    connection
        .execute("INSERT INTO projects (name) VALUES ('Thesis')", [])
        .unwrap();
    assert!(connection
        .execute("INSERT INTO projects (name) VALUES ('Thesis')", [])
        .is_err());
}
