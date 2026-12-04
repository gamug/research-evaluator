//! Revisions that belong to no project ("Unfiled", FR-032): the queries accept "no project",
//! deleting or cloning a project leaves them alone, and they cannot be compared.

use research_evaluator_lib::config::chats::first_chat;
use research_evaluator_lib::config::compare::compare_revisions;
use research_evaluator_lib::config::projects::{
    clone_project, create_project, delete_project, find_duplicate, list_projects, list_revisions,
    project_timeline,
};
use research_evaluator_lib::config::rag::chat_history;
use research_evaluator_lib::config::revision_text::{project_index_states, IndexState};
use research_evaluator_lib::config::store::Store;
use rusqlite::Connection;

struct Fixture {
    _dir: tempfile::TempDir,
    path: std::path::PathBuf,
    store: Store,
}

fn fixture() -> Fixture {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("settings.db");
    let store = Store::open(&path).unwrap();
    Fixture {
        _dir: dir,
        path,
        store,
    }
}

/// Adds a revision with SQL; `project` is `None` for Unfiled.
fn add(f: &Fixture, project: Option<i64>, hash: &str, at: &str) -> i64 {
    let connection = Connection::open(&f.path).unwrap();
    connection
        .execute(
            "INSERT INTO revisions
               (project_id, created_at, label, file_name, content_hash, section_hashes, overall, payload)
             VALUES (?1, ?3, ?2, 'thesis.docx', ?2, '{}', 3.5, '{\"steps\":[]}')",
            rusqlite::params![project, hash, at],
        )
        .unwrap();
    connection.last_insert_rowid()
}

#[test]
fn an_unfiled_revision_is_listed_in_the_unfiled_timeline_and_in_no_project() {
    let f = fixture();
    let project = create_project(&f.store, "Thesis").unwrap();
    let loose = add(&f, None, "loose", "2026-03-01T10:00:00Z");
    let filed = add(&f, Some(project), "filed", "2026-03-02T10:00:00Z");

    let unfiled: Vec<i64> = project_timeline(&f.store, None)
        .unwrap()
        .iter()
        .map(|p| p.revision_id)
        .collect();
    let in_project: Vec<i64> = project_timeline(&f.store, Some(project))
        .unwrap()
        .iter()
        .map(|p| p.revision_id)
        .collect();
    assert_eq!(unfiled, vec![loose]);
    assert_eq!(in_project, vec![filed]);
    // The project's own count does not include the loose revision.
    assert_eq!(list_projects(&f.store).unwrap()[0].revision_count, 1);
}

#[test]
fn list_revisions_returns_project_and_unfiled_rows_without_the_payload() {
    let f = fixture();
    let project = create_project(&f.store, "Thesis").unwrap();
    let older = add(&f, Some(project), "a", "2026-01-01T10:00:00Z");
    let newer = add(&f, None, "b", "2026-02-01T10:00:00Z");

    let rows = list_revisions(&f.store).unwrap();
    // Newest first.
    assert_eq!(rows.len(), 2);
    assert_eq!((rows[0].revision_id, rows[0].project_id), (newer, None));
    assert_eq!(
        (rows[1].revision_id, rows[1].project_id),
        (older, Some(project))
    );
    assert_eq!(rows[0].label.as_deref(), Some("b"));
    assert_eq!(rows[0].file_name.as_deref(), Some("thesis.docx"));
    assert_eq!(rows[0].overall, Some(3.5));
    let json = serde_json::to_value(&rows[0]).unwrap();
    assert!(json.get("payload").is_none());
    assert!(json["project_id"].is_null());
}

#[test]
fn the_same_content_is_refused_twice_in_unfiled_but_allowed_in_a_project() {
    let f = fixture();
    let project = create_project(&f.store, "Thesis").unwrap();
    let loose = add(&f, None, "same", "2026-03-01T10:00:00Z");

    // Unfiled already holds this content: a second evaluation of it there is a duplicate.
    let found = find_duplicate(&f.store, None, "same").unwrap().unwrap();
    assert_eq!(found.revision_id, loose);
    // A project is another place: the same content may be a revision of it.
    assert!(find_duplicate(&f.store, Some(project), "same")
        .unwrap()
        .is_none());
    // And the other way round.
    add(&f, Some(project), "other", "2026-03-02T10:00:00Z");
    assert!(find_duplicate(&f.store, None, "other").unwrap().is_none());
}

#[test]
fn deleting_a_project_leaves_unfiled_revisions() {
    let f = fixture();
    let project = create_project(&f.store, "Thesis").unwrap();
    add(&f, Some(project), "filed", "2026-03-01T10:00:00Z");
    let loose = add(&f, None, "loose", "2026-03-02T10:00:00Z");

    delete_project(&f.store, project).unwrap();

    let rows = list_revisions(&f.store).unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].revision_id, loose);
}

#[test]
fn cloning_a_project_does_not_copy_unfiled_revisions_or_chat() {
    let f = fixture();
    let project = create_project(&f.store, "Thesis").unwrap();
    let original = add(&f, Some(project), "filed", "2026-03-01T10:00:00Z");
    add(&f, None, "loose", "2026-03-02T10:00:00Z");
    let original_chat = first_chat(&f.store, original).unwrap();
    Connection::open(&f.path)
        .unwrap()
        .execute(
            "INSERT INTO chat_messages (revision_id, chat_id, role, content)
             VALUES (?1, ?2, 'user', 'hi')",
            rusqlite::params![original, original_chat],
        )
        .unwrap();

    let copy = clone_project(&f.store, project, "Thesis copy").unwrap();

    assert_eq!(project_timeline(&f.store, None).unwrap().len(), 1);
    let cloned = project_timeline(&f.store, Some(copy)).unwrap();
    assert_eq!(cloned.len(), 1);
    let cloned_chat = first_chat(&f.store, cloned[0].revision_id).unwrap();
    assert!(chat_history(&f.store, cloned_chat).unwrap().is_empty());
    assert_eq!(chat_history(&f.store, original_chat).unwrap().len(), 1);
}

#[test]
fn two_unfiled_revisions_cannot_be_compared() {
    let f = fixture();
    let a = add(&f, None, "a", "2026-03-01T10:00:00Z");
    let b = add(&f, None, "b", "2026-03-02T10:00:00Z");
    let error = compare_revisions(&f.store, a, b).unwrap_err();
    assert_eq!(
        error,
        "A revision that is not in a project cannot be compared. Move it to a project first."
    );
}

#[test]
fn an_unfiled_and_a_project_revision_cannot_be_compared() {
    let f = fixture();
    let project = create_project(&f.store, "Thesis").unwrap();
    let a = add(&f, None, "a", "2026-03-01T10:00:00Z");
    let b = add(&f, Some(project), "b", "2026-03-02T10:00:00Z");
    let error = compare_revisions(&f.store, a, b).unwrap_err();
    assert_eq!(
        error,
        "A revision that is not in a project cannot be compared. Move it to a project first."
    );
}

#[test]
fn index_states_can_be_listed_for_unfiled() {
    let f = fixture();
    let project = create_project(&f.store, "Thesis").unwrap();
    add(&f, Some(project), "filed", "2026-03-01T10:00:00Z");
    let loose = add(&f, None, "loose", "2026-03-02T10:00:00Z");

    let states = project_index_states(&f.store, None).unwrap();
    assert_eq!(states.len(), 1);
    assert_eq!(states[0].0, loose);
    assert_eq!(states[0].1.state, IndexState::None);
}

#[test]
fn revisions_saved_at_the_same_time_are_listed_with_the_highest_id_first() {
    let f = fixture();
    let project = create_project(&f.store, "Thesis").unwrap();
    let first = add(&f, Some(project), "a", "2026-03-01T10:00:00Z");
    let second = add(&f, None, "b", "2026-03-01T10:00:00Z");
    let third = add(&f, Some(project), "c", "2026-03-01T10:00:00Z");

    let ids: Vec<i64> = list_revisions(&f.store)
        .unwrap()
        .iter()
        .map(|row| row.revision_id)
        .collect();
    assert_eq!(ids, vec![third, second, first]);
}
