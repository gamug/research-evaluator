//! Moving a revision to another project (or to Unfiled) and renaming it (FR-032).

use research_evaluator_lib::config::chats::first_chat;
use research_evaluator_lib::config::projects::{
    create_project, move_revision, project_timeline, rename_revision,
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

fn add(f: &Fixture, project: Option<i64>, hash: &str, label: Option<&str>) -> i64 {
    let connection = Connection::open(&f.path).unwrap();
    connection
        .execute(
            "INSERT INTO revisions
               (project_id, label, file_name, content_hash, section_hashes, payload)
             VALUES (?1, ?3, 'thesis.docx', ?2, '{}', '{}')",
            rusqlite::params![project, hash, label],
        )
        .unwrap();
    connection.last_insert_rowid()
}

fn project_of(f: &Fixture, revision: i64) -> Option<i64> {
    Connection::open(&f.path)
        .unwrap()
        .query_row(
            "SELECT project_id FROM revisions WHERE id = ?1",
            [revision],
            |row| row.get(0),
        )
        .unwrap()
}

fn label_of(f: &Fixture, revision: i64) -> Option<String> {
    Connection::open(&f.path)
        .unwrap()
        .query_row(
            "SELECT label FROM revisions WHERE id = ?1",
            [revision],
            |row| row.get(0),
        )
        .unwrap()
}

fn count(f: &Fixture, table: &str) -> i64 {
    Connection::open(&f.path)
        .unwrap()
        .query_row(&format!("SELECT COUNT(*) FROM {table}"), [], |row| {
            row.get(0)
        })
        .unwrap()
}

#[test]
fn a_revision_moves_from_unfiled_into_a_project_and_back() {
    let f = fixture();
    let project = create_project(&f.store, "Thesis").unwrap();
    let revision = add(&f, None, "a", None);

    move_revision(&f.store, revision, Some(project)).unwrap();
    assert_eq!(project_of(&f, revision), Some(project));
    assert_eq!(project_timeline(&f.store, None).unwrap().len(), 0);
    assert_eq!(project_timeline(&f.store, Some(project)).unwrap().len(), 1);

    move_revision(&f.store, revision, None).unwrap();
    assert_eq!(project_of(&f, revision), None);
}

#[test]
fn moving_refuses_a_project_that_already_has_the_same_content_and_changes_nothing() {
    let f = fixture();
    let project = create_project(&f.store, "Thesis").unwrap();
    add(&f, Some(project), "same", Some("first draft"));
    let loose = add(&f, None, "same", None);
    // A report that would be lost if the refused move had half-run.
    let other = add(&f, None, "other", None);
    Connection::open(&f.path)
        .unwrap()
        .execute(
            "INSERT INTO comparison_reports (revision_a, revision_b, section, report)
             VALUES (?1, ?2, 'problem', '{}')",
            [loose, other],
        )
        .unwrap();

    let error = move_revision(&f.store, loose, Some(project)).unwrap_err();

    assert!(error.starts_with("This content is already in revision first draft ("));
    assert_eq!(project_of(&f, loose), None);
    assert_eq!(count(&f, "comparison_reports"), 1);
}

#[test]
fn moving_to_the_project_it_is_already_in_is_a_no_op() {
    let f = fixture();
    let project = create_project(&f.store, "Thesis").unwrap();
    let revision = add(&f, Some(project), "a", None);
    let other = add(&f, Some(project), "b", None);
    Connection::open(&f.path)
        .unwrap()
        .execute(
            "INSERT INTO comparison_reports (revision_a, revision_b, section, report)
             VALUES (?1, ?2, 'problem', '{}')",
            [revision, other],
        )
        .unwrap();

    move_revision(&f.store, revision, Some(project)).unwrap();

    assert_eq!(project_of(&f, revision), Some(project));
    // Nothing moved, so nothing that depended on the pair is stale.
    assert_eq!(count(&f, "comparison_reports"), 1);
}

#[test]
fn moving_to_a_project_that_does_not_exist_is_refused() {
    let f = fixture();
    let revision = add(&f, None, "a", None);
    let error = move_revision(&f.store, revision, Some(999)).unwrap_err();
    assert_eq!(error, "The project does not exist.");
    assert_eq!(project_of(&f, revision), None);
}

#[test]
fn moving_a_revision_that_does_not_exist_is_refused() {
    let f = fixture();
    let project = create_project(&f.store, "Thesis").unwrap();
    let error = move_revision(&f.store, 999, Some(project)).unwrap_err();
    assert_eq!(error, "The revision does not exist.");
}

#[test]
fn moving_deletes_the_comparison_reports_of_that_revision_only() {
    let f = fixture();
    let one = create_project(&f.store, "One").unwrap();
    let two = create_project(&f.store, "Two").unwrap();
    let a = add(&f, Some(one), "a", None);
    let b = add(&f, Some(one), "b", None);
    let c = add(&f, Some(one), "c", None);
    let connection = Connection::open(&f.path).unwrap();
    for (x, y) in [(a, b), (b, c)] {
        connection
            .execute(
                "INSERT INTO comparison_reports (revision_a, revision_b, section, report)
                 VALUES (?1, ?2, 'problem', '{}')",
                [x, y],
            )
            .unwrap();
    }

    move_revision(&f.store, a, Some(two)).unwrap();

    let left: Vec<(i64, i64)> = connection
        .prepare("SELECT revision_a, revision_b FROM comparison_reports")
        .unwrap()
        .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))
        .unwrap()
        .map(Result::unwrap)
        .collect();
    assert_eq!(left, vec![(b, c)]);
}

#[test]
fn moving_keeps_the_chat_the_text_and_the_index_of_the_revision() {
    let f = fixture();
    let one = create_project(&f.store, "One").unwrap();
    let two = create_project(&f.store, "Two").unwrap();
    let revision = add(&f, Some(one), "a", None);
    let connection = Connection::open(&f.path).unwrap();
    connection
        .execute(
            "INSERT INTO revision_chunks (revision_id, ordinal, section, text)
             VALUES (?1, 0, 'problem', 'text')",
            [revision],
        )
        .unwrap();
    connection
        .execute(
            "INSERT INTO revision_index (revision_id, state) VALUES (?1, 'ready')",
            [revision],
        )
        .unwrap();
    let chat = first_chat(&f.store, revision).unwrap();
    connection
        .execute(
            "INSERT INTO chat_messages (revision_id, chat_id, role, content)
             VALUES (?1, ?2, 'user', 'hi')",
            rusqlite::params![revision, chat],
        )
        .unwrap();

    move_revision(&f.store, revision, Some(two)).unwrap();

    assert_eq!(count(&f, "revision_chunks"), 1);
    assert_eq!(chat_history(&f.store, chat).unwrap().len(), 1);
    let states = project_index_states(&f.store, Some(two)).unwrap();
    assert_eq!(states.len(), 1);
    assert_eq!(states[0].1.state, IndexState::Ready);
}

#[test]
fn renaming_trims_and_clears_a_blank_name_to_none() {
    let f = fixture();
    let revision = add(&f, None, "a", Some("old"));

    rename_revision(&f.store, revision, "  after advisor notes  ").unwrap();
    assert_eq!(
        label_of(&f, revision).as_deref(),
        Some("after advisor notes")
    );

    rename_revision(&f.store, revision, "   ").unwrap();
    assert_eq!(label_of(&f, revision), None);
}

#[test]
fn renaming_accepts_120_characters_and_refuses_121() {
    let f = fixture();
    let revision = add(&f, None, "a", None);
    rename_revision(&f.store, revision, &"é".repeat(120)).unwrap();
    let error = rename_revision(&f.store, revision, &"é".repeat(121)).unwrap_err();
    assert_eq!(error, "A revision name can have at most 120 characters.");
    assert_eq!(label_of(&f, revision), Some("é".repeat(120)));
}

#[test]
fn renaming_a_missing_revision_is_refused() {
    let f = fixture();
    let error = rename_revision(&f.store, 999, "name").unwrap_err();
    assert_eq!(error, "The revision does not exist.");
}

#[test]
fn moving_to_unfiled_refuses_content_that_unfiled_already_has() {
    let f = fixture();
    let project = create_project(&f.store, "Thesis").unwrap();
    add(&f, None, "same", Some("loose copy"));
    let filed = add(&f, Some(project), "same", None);

    let error = move_revision(&f.store, filed, None).unwrap_err();

    assert!(error.starts_with("This content is already in revision loose copy ("));
    assert_eq!(project_of(&f, filed), Some(project));
}

#[test]
fn a_name_of_only_non_breaking_spaces_is_blank() {
    let f = fixture();
    let revision = add(&f, None, "a", Some("old"));
    rename_revision(&f.store, revision, "\u{a0}\u{a0}").unwrap();
    assert_eq!(label_of(&f, revision), None);
}
