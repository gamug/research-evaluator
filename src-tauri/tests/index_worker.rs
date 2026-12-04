//! The background worker that indexes revisions one at a time (FR-028, adr-017).

mod common;

use std::sync::atomic::Ordering;
use std::sync::Arc;
use std::time::Duration;

use common::{Gate, Probe, Recorder};
use research_evaluator_lib::config::index_worker::{EmbedderLoader, IndexWorker, INTERRUPTED};
use research_evaluator_lib::config::projects::{create_project, delete_revision};
use research_evaluator_lib::config::revision_text::{
    fail_unfinished, index_state, read_chunks, set_index_state, IndexState,
};
use research_evaluator_lib::config::store::Store;
use research_evaluator_lib::embed::{EmbedError, Embedder};
use research_evaluator_lib::parser::model::{Document, FileKind, Section, SectionKind};
use rusqlite::Connection;

const WAIT: Duration = Duration::from_secs(20);

fn setup() -> (tempfile::TempDir, std::path::PathBuf, Store, i64) {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("settings.db");
    let store = Store::open(&path).unwrap();
    let project = create_project(&store, "Thesis").unwrap();
    (dir, path, store, project)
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

fn document(text: &str) -> Document {
    let mut document = Document::new(FileKind::Docx);
    document.sections = vec![Section {
        kind: SectionKind::Problem,
        title: "Problem".to_owned(),
        text: text.to_owned(),
    }];
    document
}

fn loader(probe: &Arc<Probe>) -> EmbedderLoader {
    let probe = Arc::clone(probe);
    Box::new(move || Ok(Arc::clone(&probe) as Arc<dyn Embedder>))
}

fn worker(store: &Store, probe: &Arc<Probe>) -> (IndexWorker, Arc<Recorder>) {
    let recorder = Arc::new(Recorder::default());
    let worker = IndexWorker::start(store.clone(), loader(probe), recorder.clone());
    (worker, recorder)
}

fn chunk_rows(path: &std::path::Path, revision: i64) -> i64 {
    Connection::open(path)
        .unwrap()
        .query_row(
            "SELECT COUNT(*) FROM revision_chunks WHERE revision_id = ?1",
            [revision],
            |row| row.get(0),
        )
        .unwrap()
}

#[test]
fn a_queued_revision_is_indexed_and_reported_step_by_step() {
    let (_dir, path, store, project) = setup();
    let revision = add_revision(&path, project, "a");
    let probe = Arc::new(Probe::new());
    let (worker, recorder) = worker(&store, &probe);
    worker.enqueue(revision, document("Some text.")).unwrap();
    assert!(worker.wait_until_idle(WAIT));
    assert_eq!(
        index_state(&store, revision).unwrap().state,
        IndexState::Ready
    );
    assert_eq!(
        recorder.states_of(revision),
        [IndexState::Pending, IndexState::Indexing, IndexState::Ready]
    );
    assert_eq!(read_chunks(&store, revision).unwrap().len(), 1);
}

#[test]
fn the_model_is_loaded_once_for_many_jobs() {
    let (_dir, path, store, project) = setup();
    let probe = Arc::new(Probe::new());
    let loads = Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let counted = Arc::clone(&loads);
    let shared = Arc::clone(&probe);
    let loader: EmbedderLoader = Box::new(move || {
        counted.fetch_add(1, Ordering::SeqCst);
        Ok(Arc::clone(&shared) as Arc<dyn Embedder>)
    });
    let worker = IndexWorker::start(store.clone(), loader, Arc::new(Recorder::default()));
    for n in 0..3 {
        let revision = add_revision(&path, project, &format!("h{n}"));
        worker.enqueue(revision, document("Text.")).unwrap();
    }
    assert!(worker.wait_until_idle(WAIT));
    assert_eq!(
        loads.load(Ordering::SeqCst),
        1,
        "loading hashes 118 MB; do it once"
    );
}

#[test]
fn jobs_run_one_at_a_time() {
    let (_dir, path, store, project) = setup();
    let probe = Arc::new(Probe::slow());
    let (worker, recorder) = worker(&store, &probe);
    let revisions: Vec<i64> = (0..4)
        .map(|n| add_revision(&path, project, &format!("h{n}")))
        .collect();
    for revision in &revisions {
        worker.enqueue(*revision, document("Text.")).unwrap();
    }
    assert!(worker.wait_until_idle(WAIT));
    assert_eq!(probe.max_active.load(Ordering::SeqCst), 1);
    // First in, first out.
    let finished: Vec<i64> = recorder
        .events
        .lock()
        .unwrap()
        .iter()
        .filter(|(_, state, _)| *state == IndexState::Ready)
        .map(|(id, _, _)| *id)
        .collect();
    assert_eq!(finished, revisions);
}

#[test]
fn deleting_a_revision_cancels_its_job() {
    let (_dir, path, store, project) = setup();
    let first = add_revision(&path, project, "a");
    let second = add_revision(&path, project, "b");
    let gate = Gate::closed();
    let probe = Arc::new(Probe::behind(&gate));
    let (worker, recorder) = worker(&store, &probe);
    worker.enqueue(first, document("First.")).unwrap();
    worker.enqueue(second, document("Second.")).unwrap();
    // The first job is held at the gate; the second waits in the queue. Delete the second.
    while probe.calls.load(Ordering::SeqCst) == 0 {
        std::thread::sleep(Duration::from_millis(5));
    }
    delete_revision(&store, second).unwrap();
    gate.open();
    assert!(worker.wait_until_idle(WAIT));
    assert_eq!(
        probe.calls.load(Ordering::SeqCst),
        1,
        "the second job never reached the model"
    );
    assert_eq!(chunk_rows(&path, second), 0);
    assert_eq!(index_state(&store, second).unwrap().state, IndexState::None);
    assert_eq!(index_state(&store, first).unwrap().state, IndexState::Ready);
    assert!(!recorder.states_of(second).contains(&IndexState::Indexing));
}

#[test]
fn a_failed_index_is_reported_and_can_be_retried_from_memory() {
    let (_dir, path, store, project) = setup();
    let revision = add_revision(&path, project, "a");
    let probe = Arc::new(Probe::failing(1));
    let (worker, recorder) = worker(&store, &probe);
    worker.enqueue(revision, document("Some text.")).unwrap();
    assert!(worker.wait_until_idle(WAIT));
    let failed = index_state(&store, revision).unwrap();
    assert_eq!(failed.state, IndexState::Failed);
    assert!(failed.error.unwrap().contains("test failure"));
    // The document is still held, so a retry needs no file.
    worker.retry(revision).unwrap();
    assert!(worker.wait_until_idle(WAIT));
    assert_eq!(
        index_state(&store, revision).unwrap().state,
        IndexState::Ready
    );
    assert_eq!(
        recorder.states_of(revision),
        [
            IndexState::Pending,
            IndexState::Indexing,
            IndexState::Failed,
            IndexState::Pending,
            IndexState::Indexing,
            IndexState::Ready
        ]
    );
    // Nothing is held any more, and an unknown revision is reported.
    let error = worker.retry(revision).unwrap_err();
    assert!(error.contains("no longer"), "{error}");
}

#[test]
fn a_model_that_cannot_be_loaded_fails_the_job_and_is_tried_again_next_time() {
    let (_dir, path, store, project) = setup();
    let first = add_revision(&path, project, "a");
    let second = add_revision(&path, project, "b");
    let probe = Arc::new(Probe::new());
    let attempts = Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let counted = Arc::clone(&attempts);
    let shared = Arc::clone(&probe);
    let loader: EmbedderLoader = Box::new(move || {
        if counted.fetch_add(1, Ordering::SeqCst) == 0 {
            Err(EmbedError(
                "The embedding model file model_quantized.onnx is missing. Reinstall the application."
                    .to_owned(),
            ))
        } else {
            Ok(Arc::clone(&shared) as Arc<dyn Embedder>)
        }
    });
    let worker = IndexWorker::start(store.clone(), loader, Arc::new(Recorder::default()));
    worker.enqueue(first, document("One.")).unwrap();
    assert!(worker.wait_until_idle(WAIT));
    let failed = index_state(&store, first).unwrap();
    assert_eq!(failed.state, IndexState::Failed);
    assert!(failed.error.unwrap().contains("Reinstall"));
    worker.enqueue(second, document("Two.")).unwrap();
    assert!(worker.wait_until_idle(WAIT));
    assert_eq!(
        index_state(&store, second).unwrap().state,
        IndexState::Ready
    );
}

#[test]
fn queueing_an_unknown_revision_is_refused() {
    let (_dir, _path, store, _project) = setup();
    let probe = Arc::new(Probe::new());
    let (worker, _recorder) = worker(&store, &probe);
    let error = worker.enqueue(9999, document("Text.")).unwrap_err();
    assert_eq!(error, "The revision does not exist.");
    assert!(worker.wait_until_idle(WAIT));
    assert_eq!(probe.calls.load(Ordering::SeqCst), 0);
}

#[test]
fn an_interrupted_index_is_marked_at_startup() {
    let (_dir, path, store, project) = setup();
    let states = [
        IndexState::Pending,
        IndexState::Indexing,
        IndexState::Ready,
        IndexState::Failed,
    ];
    let revisions: Vec<i64> = states
        .iter()
        .enumerate()
        .map(|(n, state)| {
            let revision = add_revision(&path, project, &format!("h{n}"));
            set_index_state(&store, revision, *state, Some("fake"), None).unwrap();
            revision
        })
        .collect();
    assert_eq!(fail_unfinished(&store, INTERRUPTED).unwrap(), 2);
    let after: Vec<IndexState> = revisions
        .iter()
        .map(|r| index_state(&store, *r).unwrap().state)
        .collect();
    assert_eq!(
        after,
        [
            IndexState::Failed,
            IndexState::Failed,
            IndexState::Ready,
            IndexState::Failed
        ]
    );
    assert_eq!(
        index_state(&store, revisions[0]).unwrap().error.as_deref(),
        Some(INTERRUPTED)
    );
    // Running it again changes nothing.
    assert_eq!(fail_unfinished(&store, INTERRUPTED).unwrap(), 0);
}

#[test]
fn a_panicking_embedder_fails_the_job_and_the_worker_keeps_going() {
    let (_dir, path, store, project) = setup();
    let first = add_revision(&path, project, "a");
    let second = add_revision(&path, project, "b");
    let probe = Arc::new(Probe::panicking(1));
    let (worker, recorder) = worker(&store, &probe);
    worker.enqueue(first, document("First text.")).unwrap();
    worker.enqueue(second, document("Second text.")).unwrap();
    assert!(worker.wait_until_idle(WAIT));
    let failed = index_state(&store, first).unwrap();
    assert_eq!(failed.state, IndexState::Failed);
    assert!(failed.error.unwrap().contains("crashed"));
    assert_eq!(recorder.states_of(first).last(), Some(&IndexState::Failed));
    // The next job still ran, and later ones are still accepted.
    assert_eq!(
        index_state(&store, second).unwrap().state,
        IndexState::Ready
    );
    worker.retry(first).unwrap();
    assert!(worker.wait_until_idle(WAIT));
    assert_eq!(index_state(&store, first).unwrap().state, IndexState::Ready);
}

#[test]
fn a_deleted_revisions_held_document_is_dropped() {
    let (_dir, path, store, project) = setup();
    let doomed = add_revision(&path, project, "a");
    let other = add_revision(&path, project, "b");
    let probe = Arc::new(Probe::failing(1));
    let (worker, _recorder) = worker(&store, &probe);
    worker.enqueue(doomed, document("Some text.")).unwrap();
    assert!(worker.wait_until_idle(WAIT));
    assert_eq!(worker.handle().held_documents(), 1);
    delete_revision(&store, doomed).unwrap();
    // The next job notices that the revision is gone and lets its document go.
    worker.enqueue(other, document("More text.")).unwrap();
    assert!(worker.wait_until_idle(WAIT));
    assert_eq!(worker.handle().held_documents(), 0);
}
