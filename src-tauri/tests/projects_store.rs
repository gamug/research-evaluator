//! Creating, listing, renaming and deleting projects (FR-019).

use research_evaluator_lib::config::projects::{
    clone_project, create_project, delete_project, list_projects, normalize_project_name,
    rename_project,
};
use research_evaluator_lib::config::store::Store;
use rusqlite::Connection;

fn open() -> (tempfile::TempDir, std::path::PathBuf, Store) {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("settings.db");
    let store = Store::open(&path).unwrap();
    (dir, path, store)
}

fn add_revision(path: &std::path::Path, project: i64, at: &str, overall: Option<f64>) {
    Connection::open(path)
        .unwrap()
        .execute(
            "INSERT INTO revisions (project_id, created_at, content_hash, section_hashes, overall, payload)
             VALUES (?1, ?2, ?3, '{}', ?4, '{}')",
            rusqlite::params![project, at, at, overall],
        )
        .unwrap();
}

fn revisions(path: &std::path::Path) -> i64 {
    Connection::open(path)
        .unwrap()
        .query_row("SELECT COUNT(*) FROM revisions", [], |row| row.get(0))
        .unwrap()
}

#[test]
fn create_and_list_a_project() {
    let (_dir, path, store) = open();
    let id = create_project(&store, "  Thesis  ").unwrap();
    let other = create_project(&store, "Paper").unwrap();
    add_revision(&path, id, "2026-01-01T10:00:00Z", Some(3.0));
    add_revision(&path, id, "2026-02-01T10:00:00Z", Some(4.2));

    let listed = list_projects(&store).unwrap();
    assert_eq!(listed.len(), 2);
    let thesis = listed.iter().find(|p| p.id == id).unwrap();
    assert_eq!(thesis.name, "Thesis");
    assert_eq!(thesis.revision_count, 2);
    assert_eq!(
        thesis.last_revision_at.as_deref(),
        Some("2026-02-01T10:00:00Z")
    );
    assert_eq!(thesis.latest_overall, Some(4.2));
    let paper = listed.iter().find(|p| p.id == other).unwrap();
    assert_eq!(paper.revision_count, 0);
    assert_eq!(paper.last_revision_at, None);
    assert_eq!(paper.latest_overall, None);
}

#[test]
fn a_duplicate_or_empty_name_is_refused() {
    let (_dir, _path, store) = open();
    let id = create_project(&store, "Thesis").unwrap();
    assert!(create_project(&store, " Thesis ")
        .unwrap_err()
        .contains("already exists"));
    assert!(create_project(&store, "   ").is_err());
    assert!(create_project(&store, &"a".repeat(121)).is_err());
    assert!(create_project(&store, &"a".repeat(120)).is_ok());
    let other = create_project(&store, "Paper").unwrap();
    assert!(rename_project(&store, other, "Thesis")
        .unwrap_err()
        .contains("already exists"));
    assert!(rename_project(&store, id, "").is_err());
    assert_eq!(list_projects(&store).unwrap().len(), 3);
}

#[test]
fn rename_keeps_the_revisions() {
    let (_dir, path, store) = open();
    let id = create_project(&store, "Thesis").unwrap();
    add_revision(&path, id, "2026-01-01T10:00:00Z", Some(3.0));
    rename_project(&store, id, "Thesis v2").unwrap();
    // Renaming to the same name is not a clash with itself.
    rename_project(&store, id, "Thesis v2").unwrap();
    let listed = list_projects(&store).unwrap();
    assert_eq!(listed[0].name, "Thesis v2");
    assert_eq!(listed[0].revision_count, 1);
    assert!(rename_project(&store, 999, "Nope").is_err());
}

#[test]
fn delete_removes_the_project() {
    let (_dir, path, store) = open();
    let id = create_project(&store, "Thesis").unwrap();
    let kept = create_project(&store, "Paper").unwrap();
    add_revision(&path, id, "2026-01-01T10:00:00Z", None);
    add_revision(&path, kept, "2026-01-02T10:00:00Z", None);
    delete_project(&store, id).unwrap();
    let listed = list_projects(&store).unwrap();
    assert_eq!(listed.len(), 1);
    assert_eq!(listed[0].id, kept);
    assert_eq!(revisions(&path), 1);
    assert!(delete_project(&store, id).is_err());
}

#[test]
fn a_name_has_no_surrounding_space() {
    assert_eq!(normalize_project_name("  a b  "), Ok("a b".to_owned()));
}

#[test]
fn the_name_unfiled_is_kept_for_revisions_that_are_in_no_project() {
    // A project with that name would sit beside the fixed Unfiled group and show as a second
    // "Unfiled" in every list of places a revision can go.
    let (_dir, _path, store) = open();
    let expected = "The name \"Unfiled\" is kept for revisions that are in no project.";
    for name in ["Unfiled", "unfiled", "  UNFILED  "] {
        assert_eq!(
            create_project(&store, name).unwrap_err(),
            expected,
            "{name}"
        );
    }
    let id = create_project(&store, "Thesis").unwrap();
    assert_eq!(rename_project(&store, id, "Unfiled").unwrap_err(), expected);
    assert_eq!(clone_project(&store, id, "unfiled").unwrap_err(), expected);
    // A name that only contains the word is fine.
    create_project(&store, "Unfiled drafts").unwrap();
}
