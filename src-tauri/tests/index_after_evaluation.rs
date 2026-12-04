//! Indexing starts after the revision is saved and never holds back the evaluation (FR-028).

mod common;

use std::sync::atomic::Ordering;
use std::sync::Arc;
use std::time::Duration;

use common::{Gate, Probe, Recorder};
use research_evaluator_lib::commands::consent::accept_consent_with;
use research_evaluator_lib::commands::evaluation::{
    start_in_project_with, EvaluationSession, ProjectBinding,
};
use research_evaluator_lib::config::index_worker::{EmbedderLoader, IndexWorker};
use research_evaluator_lib::config::projects::{create_project, project_timeline};
use research_evaluator_lib::config::revision_text::{index_state, read_chunks, IndexState};
use research_evaluator_lib::config::store::Store;
use research_evaluator_lib::embed::Embedder;
use research_evaluator_lib::llm::{CompletionRequest, LlmError, LlmProvider};
use research_evaluator_lib::parser::model::{Document, FileKind, Section, SectionKind};

struct Fake;

impl LlmProvider for Fake {
    async fn validate_key(&self, _key: &str) -> Result<(), LlmError> {
        Ok(())
    }
    async fn complete(&self, _request: &CompletionRequest) -> Result<String, LlmError> {
        Ok(
            r#"{"score":4,"justification":"j","evidence":["a verbatim quote from the paper"],"recommendations":["r"]}"#
                .to_owned(),
        )
    }
}

fn document() -> Document {
    let mut document = Document::new(FileKind::Docx);
    document.name = Some("thesis.docx".to_owned());
    let kinds = [
        (SectionKind::Problem, "Introduction"),
        (SectionKind::Objectives, "Objectives"),
        (SectionKind::LiteratureReview, "Background"),
        (SectionKind::Methodology, "Methods"),
        (SectionKind::Results, "Results"),
        (SectionKind::Conclusions, "Conclusions"),
    ];
    document.sections = kinds
        .iter()
        .map(|(kind, title)| Section {
            kind: *kind,
            title: (*title).to_owned(),
            text: format!("text of {title}"),
        })
        .collect();
    document.paragraphs = document.sections.iter().map(|s| s.text.clone()).collect();
    document
}

fn setup(
    probe: &Arc<Probe>,
) -> (
    tempfile::TempDir,
    Store,
    i64,
    EvaluationSession,
    IndexWorker,
) {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::open(&dir.path().join("settings.db")).unwrap();
    accept_consent_with(&store).unwrap();
    let project = create_project(&store, "Thesis").unwrap();
    let shared = Arc::clone(probe);
    let loader: EmbedderLoader = Box::new(move || Ok(Arc::clone(&shared) as Arc<dyn Embedder>));
    let worker = IndexWorker::start(store.clone(), loader, Arc::new(Recorder::default()));
    let session = EvaluationSession::default();
    session.set_indexer(worker.handle());
    (dir, store, project, session, worker)
}

async fn run(
    store: &Store,
    session: &EvaluationSession,
    project: Option<i64>,
) -> research_evaluator_lib::skill::run::RunReport {
    start_in_project_with(
        store,
        session,
        &Fake,
        document(),
        false,
        project.map(|id| ProjectBinding::new(id, None)),
        &|_| {},
    )
    .await
    .unwrap()
}

#[tokio::test]
async fn the_evaluation_returns_before_indexing_finishes() {
    let gate = Gate::closed();
    let probe = Arc::new(Probe::behind(&gate));
    let (_dir, store, project, session, worker) = setup(&probe);
    // If the run waited for the index, the model would be stuck at the closed gate and this
    // would time out instead of returning.
    let report = tokio::time::timeout(
        Duration::from_secs(20),
        run(&store, &session, Some(project)),
    )
    .await
    .expect("the evaluation must not wait for the index");
    assert!(report.overall.is_some() && report.save_error.is_none());
    let revision = project_timeline(&store, Some(project)).unwrap()[0].revision_id;
    let during = index_state(&store, revision).unwrap().state;
    assert!(
        matches!(during, IndexState::Pending | IndexState::Indexing),
        "still being indexed: {during:?}"
    );
    gate.open();
    assert!(worker.wait_until_idle(Duration::from_secs(20)));
    assert_eq!(
        index_state(&store, revision).unwrap().state,
        IndexState::Ready
    );
    // The text that was indexed is the document that was evaluated.
    let texts: Vec<String> = read_chunks(&store, revision)
        .unwrap()
        .into_iter()
        .map(|c| c.text)
        .collect();
    assert!(texts.contains(&"text of Methods".to_owned()), "{texts:?}");
}

#[tokio::test]
async fn a_failed_index_does_not_fail_the_evaluation() {
    let probe = Arc::new(Probe::failing(1));
    let (_dir, store, project, session, worker) = setup(&probe);
    let report = run(&store, &session, Some(project)).await;
    assert!(report.overall.is_some(), "the evaluation completed");
    assert!(report.save_error.is_none(), "{:?}", report.save_error);
    assert!(worker.wait_until_idle(Duration::from_secs(20)));
    let revision = project_timeline(&store, Some(project)).unwrap()[0].revision_id;
    assert_eq!(
        index_state(&store, revision).unwrap().state,
        IndexState::Failed
    );
    assert_eq!(
        project_timeline(&store, Some(project)).unwrap().len(),
        1,
        "the revision is kept"
    );
}

#[tokio::test]
async fn an_unfiled_evaluation_is_indexed_like_any_other() {
    // It is stored as a revision with no project (FR-032), so the chat needs its index too.
    let probe = Arc::new(Probe::new());
    let (_dir, store, _project, session, worker) = setup(&probe);
    let report = run(&store, &session, None).await;
    assert!(report.overall.is_some());
    let revision = report.revision_id.expect("the revision was stored");
    assert!(worker.wait_until_idle(Duration::from_secs(20)));
    assert!(probe.calls.load(Ordering::SeqCst) > 0);
    assert_eq!(
        index_state(&store, revision).unwrap().state,
        IndexState::Ready
    );
}

#[tokio::test]
async fn an_evaluation_without_a_worker_still_saves_the_revision() {
    // Tests and tools that build a session with no worker keep working.
    let dir = tempfile::tempdir().unwrap();
    let store = Store::open(&dir.path().join("settings.db")).unwrap();
    accept_consent_with(&store).unwrap();
    let project = create_project(&store, "Thesis").unwrap();
    let report = run(&store, &EvaluationSession::default(), Some(project)).await;
    assert!(report.overall.is_some() && report.save_error.is_none());
    let revision = project_timeline(&store, Some(project)).unwrap()[0].revision_id;
    assert_eq!(
        index_state(&store, revision).unwrap().state,
        IndexState::None
    );
}
