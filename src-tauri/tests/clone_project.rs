//! Cloning a project with its revisions (FR-025).

use research_evaluator_lib::config::projects::{
    clone_project, create_project, delete_revision, find_duplicate, list_projects, project_timeline,
};
use research_evaluator_lib::config::store::Store;
use rusqlite::Connection;

fn add(path: &std::path::Path, project: i64, at: &str, label: &str, hash: &str) -> i64 {
    let connection = Connection::open(path).unwrap();
    connection
        .execute(
            "INSERT INTO revisions (project_id, created_at, label, file_name, content_hash, section_hashes, overall, payload)
             VALUES (?1, ?2, ?3, 'thesis.docx', ?4, '{\"problem\":\"h\"}', 3.5, '{\"overall\":3.5}')",
            rusqlite::params![project, at, label, hash],
        )
        .unwrap();
    connection.last_insert_rowid()
}

fn setup() -> (tempfile::TempDir, std::path::PathBuf, Store, i64) {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("settings.db");
    let store = Store::open(&path).unwrap();
    let project = create_project(&store, "Thesis").unwrap();
    add(&path, project, "2026-01-01T10:00:00Z", "v1", "hash-1");
    add(&path, project, "2026-02-01T10:00:00Z", "v2", "hash-2");
    (dir, path, store, project)
}

fn count(path: &std::path::Path, table: &str) -> i64 {
    Connection::open(path)
        .unwrap()
        .query_row(&format!("SELECT COUNT(*) FROM {table}"), [], |r| r.get(0))
        .unwrap()
}

#[test]
fn the_clone_has_the_same_revisions() {
    let (_dir, path, store, source) = setup();
    let copy = clone_project(&store, source, "  Thesis copy ").unwrap();
    assert_ne!(copy, source);
    let a = project_timeline(&store, Some(source)).unwrap();
    let b = project_timeline(&store, Some(copy)).unwrap();
    assert_eq!(b.len(), 2);
    for (x, y) in a.iter().zip(&b) {
        assert_eq!(
            (&x.created_at, &x.label, &x.file_name, x.overall),
            (&y.created_at, &y.label, &y.file_name, y.overall)
        );
        assert_ne!(x.revision_id, y.revision_id);
    }
    let from: Option<i64> = Connection::open(&path)
        .unwrap()
        .query_row(
            "SELECT cloned_from FROM projects WHERE id = ?1",
            [copy],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(from, Some(source));
    let listed = list_projects(&store).unwrap();
    assert_eq!(
        listed.iter().find(|p| p.id == copy).unwrap().name,
        "Thesis copy"
    );
}

#[test]
fn editing_the_clone_does_not_change_the_source() {
    let (_dir, _path, store, source) = setup();
    let copy = clone_project(&store, source, "Copy").unwrap();
    let first_of_copy = project_timeline(&store, Some(copy)).unwrap()[0].revision_id;
    delete_revision(&store, first_of_copy).unwrap();
    assert_eq!(project_timeline(&store, Some(copy)).unwrap().len(), 1);
    assert_eq!(project_timeline(&store, Some(source)).unwrap().len(), 2);
}

#[test]
fn the_clone_refuses_a_copied_content() {
    let (_dir, _path, store, source) = setup();
    let copy = clone_project(&store, source, "Copy").unwrap();
    let found = find_duplicate(&store, Some(copy), "hash-2")
        .unwrap()
        .unwrap();
    assert_eq!(found.label.as_deref(), Some("v2"));
}

#[test]
fn a_failed_clone_leaves_nothing_behind() {
    let (_dir, path, store, source) = setup();
    // A name that is taken, an empty name and an unknown source change nothing.
    assert!(clone_project(&store, source, "Thesis").is_err());
    assert!(clone_project(&store, source, " ").is_err());
    assert!(clone_project(&store, 999, "Ghost").is_err());
    assert_eq!(
        (count(&path, "projects"), count(&path, "revisions")),
        (1, 2)
    );

    // A failure in the middle of the copy: the second revision cannot be inserted.
    Connection::open(&path)
        .unwrap()
        .execute_batch(
            "CREATE TRIGGER stop BEFORE INSERT ON revisions WHEN NEW.label = 'v2'
             BEGIN SELECT RAISE(ABORT, 'stopped'); END;",
        )
        .unwrap();
    assert!(clone_project(&store, source, "Half").is_err());
    assert_eq!(
        (count(&path, "projects"), count(&path, "revisions")),
        (1, 2)
    );
    assert!(list_projects(&store)
        .unwrap()
        .iter()
        .all(|p| p.name != "Half"));
}
