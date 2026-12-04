//! The timeline of a project and the stored report of one revision (FR-022).

use research_evaluator_lib::config::projects::{create_project, get_revision, project_timeline};
use research_evaluator_lib::config::store::Store;
use rusqlite::Connection;

fn setup() -> (tempfile::TempDir, std::path::PathBuf, Store, i64) {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("settings.db");
    let store = Store::open(&path).unwrap();
    let project = create_project(&store, "Thesis").unwrap();
    (dir, path, store, project)
}

fn add(
    path: &std::path::Path,
    project: i64,
    at: &str,
    label: Option<&str>,
    overall: Option<f64>,
    payload: &str,
) -> i64 {
    let connection = Connection::open(path).unwrap();
    connection
        .execute(
            "INSERT INTO revisions (project_id, created_at, label, file_name, content_hash, section_hashes, overall, payload)
             VALUES (?1, ?2, ?3, 'thesis.docx', ?2, '{}', ?4, ?5)",
            rusqlite::params![project, at, label, overall, payload],
        )
        .unwrap();
    connection.last_insert_rowid()
}

#[test]
fn the_timeline_is_ordered_by_date() {
    let (_dir, path, store, project) = setup();
    let other = create_project(&store, "Other").unwrap();
    add(
        &path,
        project,
        "2026-03-01T10:00:00Z",
        Some("third"),
        Some(4.5),
        "{}",
    );
    add(
        &path,
        project,
        "2026-01-01T10:00:00Z",
        Some("first"),
        Some(3.0),
        "{}",
    );
    add(&path, project, "2026-02-01T10:00:00Z", None, None, "{}");
    add(
        &path,
        other,
        "2026-01-15T10:00:00Z",
        Some("not mine"),
        Some(1.0),
        "{}",
    );
    let points = project_timeline(&store, Some(project)).unwrap();
    let dates: Vec<&str> = points.iter().map(|p| p.created_at.as_str()).collect();
    assert_eq!(
        dates,
        [
            "2026-01-01T10:00:00Z",
            "2026-02-01T10:00:00Z",
            "2026-03-01T10:00:00Z"
        ]
    );
    assert_eq!(points[0].label.as_deref(), Some("first"));
    assert_eq!(points[1].overall, None);
    assert_eq!(points[2].overall, Some(4.5));
    assert!(project_timeline(&store, Some(999)).unwrap().is_empty());
}

#[test]
fn the_timeline_carries_no_payload() {
    let (_dir, path, store, project) = setup();
    add(
        &path,
        project,
        "2026-01-01T10:00:00Z",
        None,
        Some(3.0),
        r#"{"steps":["PAYLOAD-MARK"]}"#,
    );
    let points = project_timeline(&store, Some(project)).unwrap();
    let json = serde_json::to_string(&points).unwrap();
    assert!(!json.contains("PAYLOAD-MARK") && !json.contains("payload"));
}

#[test]
fn get_revision_returns_the_stored_report() {
    let (_dir, path, store, project) = setup();
    let id = add(
        &path,
        project,
        "2026-01-01T10:00:00Z",
        None,
        Some(3.0),
        r#"{"overall":3.0,"language":"en"}"#,
    );
    let report = get_revision(&store, id).unwrap();
    assert_eq!(report["overall"], 3.0);
    assert_eq!(report["language"], "en");
    assert!(get_revision(&store, id + 1).is_err());
}
