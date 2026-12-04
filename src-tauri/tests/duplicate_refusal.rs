//! A file whose content is already a revision of the chosen project is refused before any cost
//! estimate or model call (FR-021).

use std::sync::Mutex;

use research_evaluator_lib::commands::consent::accept_consent_with;
use research_evaluator_lib::commands::evaluation::{
    estimate_in_project_with, start_in_project_with, EvaluationSession, ProjectBinding,
};
use research_evaluator_lib::config::projects::create_project;
use research_evaluator_lib::config::store::Store;
use research_evaluator_lib::llm::{CompletionRequest, LlmError, LlmProvider};
use research_evaluator_lib::parser::fingerprint::fingerprint;
use research_evaluator_lib::parser::model::{Document, FileKind, Section, SectionKind};

#[derive(Default)]
struct Fake {
    calls: Mutex<usize>,
}

impl LlmProvider for Fake {
    async fn validate_key(&self, _key: &str) -> Result<(), LlmError> {
        Ok(())
    }
    async fn complete(&self, _request: &CompletionRequest) -> Result<String, LlmError> {
        *self.calls.lock().unwrap() += 1;
        Ok(
            r#"{"score":4,"justification":"j","evidence":["q"],"recommendations":["r"]}"#
                .to_owned(),
        )
    }
}

fn document(text: &str) -> Document {
    let mut document = Document::new(FileKind::Docx);
    document.paragraphs = vec![text.to_owned()];
    document.sections.push(Section {
        kind: SectionKind::Problem,
        title: "Introduction".to_owned(),
        text: text.to_owned(),
    });
    document
}

fn store() -> (tempfile::TempDir, Store) {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::open(&dir.path().join("settings.db")).unwrap();
    accept_consent_with(&store).unwrap();
    (dir, store)
}

/// Adds a revision of `document` to `project`, as WI-028 will when a run completes.
fn add_revision(dir: &tempfile::TempDir, project: i64, document: &Document, label: Option<&str>) {
    let print = fingerprint(document);
    rusqlite::Connection::open(dir.path().join("settings.db"))
        .unwrap()
        .execute(
            "INSERT INTO revisions (project_id, created_at, label, content_hash, section_hashes, payload)
             VALUES (?1, '2026-03-04T10:00:00Z', ?2, ?3, '{}', '{}')",
            rusqlite::params![project, label, print.whole],
        )
        .unwrap();
}

#[tokio::test]
async fn a_duplicate_is_refused_and_names_the_revision() {
    let (dir, store) = store();
    let project = create_project(&store, "Thesis").unwrap();
    add_revision(&dir, project, &document("We study X."), Some("v1"));

    // The same words in other case and spacing are the same content.
    let error =
        estimate_in_project_with(&store, &document("we  STUDY x."), Some(project)).unwrap_err();
    assert_eq!(
        error,
        "This content is already in revision v1 (2026-03-04)."
    );

    let provider = Fake::default();
    let error = start_in_project_with(
        &store,
        &EvaluationSession::default(),
        &provider,
        document("We study X."),
        false,
        Some(ProjectBinding::new(project, None)),
        &|_| {},
    )
    .await
    .unwrap_err();
    assert!(error.contains("revision v1"), "{error}");
}

#[tokio::test]
async fn the_same_file_twice_with_no_project_is_refused_with_the_duplicate_sentence() {
    let (_dir, store) = store();
    let provider = Fake::default();
    // The first evaluation of the file is stored as an Unfiled revision.
    let first = start_in_project_with(
        &store,
        &EvaluationSession::default(),
        &provider,
        document("We study X."),
        false,
        None,
        &|_| {},
    )
    .await
    .unwrap();
    assert!(first.revision_id.is_some());
    let calls = *provider.calls.lock().unwrap();

    let message = "This content is already in revision #1 (";
    let error = estimate_in_project_with(&store, &document("we  STUDY x."), None).unwrap_err();
    assert!(error.starts_with(message), "{error}");
    let error = start_in_project_with(
        &store,
        &EvaluationSession::default(),
        &provider,
        document("We study X."),
        true,
        None,
        &|_| {},
    )
    .await
    .unwrap_err();
    assert!(error.starts_with(message), "{error}");
    assert_eq!(*provider.calls.lock().unwrap(), calls, "no call was made");
}

#[tokio::test]
async fn a_duplicate_makes_no_llm_call() {
    let (dir, store) = store();
    let project = create_project(&store, "Thesis").unwrap();
    add_revision(&dir, project, &document("We study X."), None);
    let provider = Fake::default();
    let session = EvaluationSession::default();
    let error = start_in_project_with(
        &store,
        &session,
        &provider,
        document("We study X."),
        true,
        Some(ProjectBinding::new(project, None)),
        &|_| {},
    )
    .await
    .unwrap_err();
    assert!(error.contains("revision #1"), "{error}");
    assert_eq!(*provider.calls.lock().unwrap(), 0);
}

#[tokio::test]
async fn the_same_content_in_another_project_is_accepted() {
    let (dir, store) = store();
    let thesis = create_project(&store, "Thesis").unwrap();
    let paper = create_project(&store, "Paper").unwrap();
    add_revision(&dir, thesis, &document("We study X."), Some("v1"));
    assert!(estimate_in_project_with(&store, &document("We study X."), Some(paper)).is_ok());
    let provider = Fake::default();
    let report = start_in_project_with(
        &store,
        &EvaluationSession::default(),
        &provider,
        document("We study X."),
        false,
        Some(ProjectBinding::new(paper, None)),
        &|_| {},
    )
    .await
    .unwrap();
    assert!(report.overall.is_some());
    assert!(*provider.calls.lock().unwrap() > 0);
}

#[test]
fn a_duplicate_is_refused_before_the_cost_estimate() {
    let (dir, store) = store();
    let project = create_project(&store, "Thesis").unwrap();
    // Far above the default cap: without the duplicate check this would ask for confirmation.
    let big = document(&"a".repeat(9_000_000));
    add_revision(&dir, project, &big, Some("big"));
    let error = estimate_in_project_with(&store, &big, Some(project)).unwrap_err();
    assert!(error.contains("already in revision big"), "{error}");
}

#[test]
fn without_a_project_nothing_is_compared() {
    let (dir, store) = store();
    let project = create_project(&store, "Thesis").unwrap();
    add_revision(&dir, project, &document("We study X."), Some("v1"));
    assert!(estimate_in_project_with(&store, &document("We study X."), None).is_ok());
}

#[test]
fn the_estimate_still_refuses_without_consent() {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::open(&dir.path().join("settings.db")).unwrap();
    assert!(estimate_in_project_with(&store, &document("x"), None).is_err());
}
