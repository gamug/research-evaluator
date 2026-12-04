//! Reading the index state of every revision of a project, for the revision list (FR-028).

use research_evaluator_lib::config::projects::create_project;
use research_evaluator_lib::config::revision_text::{
    project_index_states, set_index_state, IndexState,
};
use research_evaluator_lib::config::store::Store;
use rusqlite::Connection;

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

#[test]
fn every_revision_of_the_project_has_a_state_and_only_its_own() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("settings.db");
    let store = Store::open(&path).unwrap();
    let mine = create_project(&store, "Thesis").unwrap();
    let other = create_project(&store, "Paper").unwrap();
    let ready = add_revision(&path, mine, "a");
    let failed = add_revision(&path, mine, "b");
    let untouched = add_revision(&path, mine, "c");
    let foreign = add_revision(&path, other, "d");
    set_index_state(&store, ready, IndexState::Ready, Some("m"), None).unwrap();
    set_index_state(&store, failed, IndexState::Failed, None, Some("It broke.")).unwrap();
    set_index_state(&store, foreign, IndexState::Ready, Some("m"), None).unwrap();

    let states = project_index_states(&store, Some(mine)).unwrap();
    let ids: Vec<i64> = states.iter().map(|(id, _)| *id).collect();
    assert_eq!(ids, [ready, failed, untouched]);
    assert_eq!(states[0].1.state, IndexState::Ready);
    assert_eq!(states[1].1.state, IndexState::Failed);
    assert_eq!(states[1].1.error.as_deref(), Some("It broke."));
    // A revision saved before indexing existed has no row, which reads as no index.
    assert_eq!(states[2].1.state, IndexState::None);
}

#[test]
fn a_project_without_revisions_has_no_states() {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::open(&dir.path().join("settings.db")).unwrap();
    let project = create_project(&store, "Empty").unwrap();
    assert!(project_index_states(&store, Some(project))
        .unwrap()
        .is_empty());
}
