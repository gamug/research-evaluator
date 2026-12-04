//! Adding the text of an older revision from the file it was made from (FR-031).

mod common;

use std::path::{Path, PathBuf};
use std::sync::atomic::Ordering;
use std::sync::Arc;
use std::time::Duration;

use common::{Probe, Recorder};
use research_evaluator_lib::config::index_worker::{EmbedderLoader, IndexWorker};
use research_evaluator_lib::config::indexing::{add_text_from_file, WRONG_FILE};
use research_evaluator_lib::config::projects::create_project;
use research_evaluator_lib::config::revision_text::{index_state, read_chunks, IndexState};
use research_evaluator_lib::config::store::Store;
use research_evaluator_lib::embed::Embedder;
use research_evaluator_lib::parser::fingerprint::fingerprint;
use research_evaluator_lib::parser::parse_document;
use rusqlite::Connection;

const WAIT: Duration = Duration::from_secs(20);

fn fixture(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("fixtures")
        .join(name)
}

/// A revision saved the way an old one was: its fingerprints, no text.
fn old_revision(path: &Path, project: i64, from: &Path) -> i64 {
    let print = fingerprint(&parse_document(from).unwrap());
    revision_with(
        path,
        project,
        &print.whole,
        &serde_json::to_string(&print.sections).unwrap(),
    )
}

fn revision_with(path: &Path, project: i64, whole: &str, sections: &str) -> i64 {
    let connection = Connection::open(path).unwrap();
    connection
        .execute(
            "INSERT INTO revisions (project_id, content_hash, section_hashes, payload)
             VALUES (?1, ?2, ?3, '{}')",
            rusqlite::params![project, whole, sections],
        )
        .unwrap();
    connection.last_insert_rowid()
}

struct Setup {
    _dir: tempfile::TempDir,
    path: PathBuf,
    store: Store,
    project: i64,
    probe: Arc<Probe>,
    worker: IndexWorker,
}

fn setup() -> Setup {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("settings.db");
    let store = Store::open(&path).unwrap();
    let project = create_project(&store, "Thesis").unwrap();
    let probe = Arc::new(Probe::new());
    let shared = Arc::clone(&probe);
    let loader: EmbedderLoader = Box::new(move || Ok(Arc::clone(&shared) as Arc<dyn Embedder>));
    let worker = IndexWorker::start(store.clone(), loader, Arc::new(Recorder::default()));
    Setup {
        _dir: dir,
        path,
        store,
        project,
        probe,
        worker,
    }
}

#[test]
fn the_matching_file_is_indexed() {
    let s = setup();
    let file = fixture("thesis_en.docx");
    let revision = old_revision(&s.path, s.project, &file);
    assert_eq!(
        index_state(&s.store, revision).unwrap().state,
        IndexState::None
    );
    add_text_from_file(&s.store, &s.worker.handle(), revision, &file).unwrap();
    assert!(s.worker.wait_until_idle(WAIT));
    assert_eq!(
        index_state(&s.store, revision).unwrap().state,
        IndexState::Ready
    );
    assert!(!read_chunks(&s.store, revision).unwrap().is_empty());
}

#[test]
fn a_different_file_is_refused_with_a_message() {
    let s = setup();
    let revision = old_revision(&s.path, s.project, &fixture("thesis_en.docx"));
    let error = add_text_from_file(
        &s.store,
        &s.worker.handle(),
        revision,
        &fixture("tesis_es.docx"),
    )
    .unwrap_err();
    assert_eq!(error, WRONG_FILE);
    assert_eq!(
        error,
        "This file is not the one this revision was made from."
    );
    assert!(s.worker.wait_until_idle(WAIT));
    // Nothing was stored and nothing was embedded.
    assert_eq!(
        index_state(&s.store, revision).unwrap().state,
        IndexState::None
    );
    assert!(read_chunks(&s.store, revision).unwrap().is_empty());
    assert_eq!(s.probe.calls.load(Ordering::SeqCst), 0);
}

#[test]
fn a_revision_that_already_has_text_is_not_indexed_twice() {
    let s = setup();
    let file = fixture("thesis_en.docx");
    let revision = old_revision(&s.path, s.project, &file);
    add_text_from_file(&s.store, &s.worker.handle(), revision, &file).unwrap();
    assert!(s.worker.wait_until_idle(WAIT));
    let calls = s.probe.calls.load(Ordering::SeqCst);
    let error = add_text_from_file(&s.store, &s.worker.handle(), revision, &file).unwrap_err();
    assert!(error.contains("already has its text"), "{error}");
    assert!(s.worker.wait_until_idle(WAIT));
    assert_eq!(s.probe.calls.load(Ordering::SeqCst), calls);
}

#[test]
fn a_file_that_cannot_be_read_is_reported_as_such() {
    let s = setup();
    let revision = old_revision(&s.path, s.project, &fixture("thesis_en.docx"));
    let error = add_text_from_file(
        &s.store,
        &s.worker.handle(),
        revision,
        &fixture("not_a_docx.docx"),
    )
    .unwrap_err();
    assert!(error.contains("not a valid Word"), "{error}");
    assert_eq!(
        index_state(&s.store, revision).unwrap().state,
        IndexState::None
    );
}

#[test]
fn an_unknown_revision_is_refused() {
    let s = setup();
    let error = add_text_from_file(
        &s.store,
        &s.worker.handle(),
        999,
        &fixture("thesis_en.docx"),
    )
    .unwrap_err();
    assert!(error.contains("does not exist"), "{error}");
}

#[test]
fn a_failed_index_can_be_replaced_by_adding_the_text_again() {
    let s = setup();
    let file = fixture("thesis_en.docx");
    let revision = old_revision(&s.path, s.project, &file);
    s.probe.failures.store(1, Ordering::SeqCst);
    add_text_from_file(&s.store, &s.worker.handle(), revision, &file).unwrap();
    assert!(s.worker.wait_until_idle(WAIT));
    assert_eq!(
        index_state(&s.store, revision).unwrap().state,
        IndexState::Failed
    );
    // After a restart the held document is gone; the file is the way back.
    add_text_from_file(&s.store, &s.worker.handle(), revision, &file).unwrap();
    assert!(s.worker.wait_until_idle(WAIT));
    assert_eq!(
        index_state(&s.store, revision).unwrap().state,
        IndexState::Ready
    );
}

#[test]
fn a_file_with_the_same_text_under_other_headings_is_refused() {
    let s = setup();
    let file = fixture("thesis_en.docx");
    let print = fingerprint(&parse_document(&file).unwrap());
    // The same paragraphs, but the evaluation saw a section this file does not have.
    let mut sections = print.sections.clone();
    sections.insert("methodology".to_owned(), "0".repeat(64));
    let revision = revision_with(
        &s.path,
        s.project,
        &print.whole,
        &serde_json::to_string(&sections).unwrap(),
    );
    let error = add_text_from_file(&s.store, &s.worker.handle(), revision, &file).unwrap_err();
    assert_eq!(error, WRONG_FILE);
    assert_eq!(
        index_state(&s.store, revision).unwrap().state,
        IndexState::None
    );
}

#[test]
fn a_revision_without_section_hashes_matches_on_the_whole_text() {
    let s = setup();
    let file = fixture("thesis_en.docx");
    let print = fingerprint(&parse_document(&file).unwrap());
    let revision = revision_with(&s.path, s.project, &print.whole, "{}");
    add_text_from_file(&s.store, &s.worker.handle(), revision, &file).unwrap();
    assert!(s.worker.wait_until_idle(WAIT));
    assert_eq!(
        index_state(&s.store, revision).unwrap().state,
        IndexState::Ready
    );
}
