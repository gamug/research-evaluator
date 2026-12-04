//! Deleting one revision of a project (FR-024).

use research_evaluator_lib::config::projects::{
    create_project, delete_revision, find_duplicate, list_projects, project_timeline,
};
use research_evaluator_lib::config::store::Store;
use rusqlite::Connection;

fn add(path: &std::path::Path, project: i64, at: &str, hash: &str) -> i64 {
    let connection = Connection::open(path).unwrap();
    connection
        .execute(
            "INSERT INTO revisions (project_id, created_at, content_hash, section_hashes, payload)
             VALUES (?1, ?2, ?3, '{}', '{}')",
            rusqlite::params![project, at, hash],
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

#[test]
fn deleting_a_revision_leaves_the_others() {
    let (_dir, path, store, project) = setup();
    let other = create_project(&store, "Other").unwrap();
    let first = add(&path, project, "2026-01-01T10:00:00Z", "a");
    let second = add(&path, project, "2026-02-01T10:00:00Z", "b");
    let elsewhere = add(&path, other, "2026-01-01T10:00:00Z", "a");
    delete_revision(&store, first).unwrap();
    let left: Vec<i64> = project_timeline(&store, Some(project))
        .unwrap()
        .iter()
        .map(|p| p.revision_id)
        .collect();
    assert_eq!(left, [second]);
    assert_eq!(
        project_timeline(&store, Some(other)).unwrap()[0].revision_id,
        elsewhere
    );
    // The project itself stays, with its count updated.
    let summary = list_projects(&store).unwrap();
    assert_eq!(
        summary
            .iter()
            .find(|p| p.id == project)
            .unwrap()
            .revision_count,
        1
    );
}

#[test]
fn the_deleted_content_can_be_evaluated_again() {
    let (_dir, path, store, project) = setup();
    let id = add(&path, project, "2026-01-01T10:00:00Z", "same-hash");
    assert!(find_duplicate(&store, Some(project), "same-hash")
        .unwrap()
        .is_some());
    delete_revision(&store, id).unwrap();
    assert!(find_duplicate(&store, Some(project), "same-hash")
        .unwrap()
        .is_none());
}

#[test]
fn deleting_an_unknown_revision_reports_it() {
    let (_dir, path, store, project) = setup();
    let id = add(&path, project, "2026-01-01T10:00:00Z", "a");
    assert!(delete_revision(&store, id + 1)
        .unwrap_err()
        .contains("does not exist"));
    delete_revision(&store, id).unwrap();
    // A second delete of the same revision is also reported.
    assert!(delete_revision(&store, id).is_err());
}
