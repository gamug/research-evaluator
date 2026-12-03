//! A complete evaluation inside a project is stored as a revision, whatever the persistence
//! setting is (FR-020).

use std::sync::Mutex;

use research_evaluator_lib::commands::consent::accept_consent_with;
use research_evaluator_lib::commands::evaluation::{
    retry_steps_with, start_in_project_with, EvaluationSession, ProjectBinding,
};
use research_evaluator_lib::config::history::set_persist_evaluations_with;
use research_evaluator_lib::config::projects::create_project;
use research_evaluator_lib::config::store::Store;
use research_evaluator_lib::llm::{CompletionRequest, LlmError, LlmProvider};
use research_evaluator_lib::parser::model::{Document, FileKind, Section, SectionKind};
use research_evaluator_lib::skill::Step;
use rusqlite::Connection;

/// Fails the methodology step with a key error (never retried) while `broken` is true.
struct Fake {
    broken: Mutex<bool>,
}

impl LlmProvider for Fake {
    async fn validate_key(&self, _key: &str) -> Result<(), LlmError> {
        Ok(())
    }
    async fn complete(&self, request: &CompletionRequest) -> Result<String, LlmError> {
        let payload: serde_json::Value = serde_json::from_str(&request.user).unwrap();
        if payload["step"] == "methodology" && *self.broken.lock().unwrap() {
            return Err(LlmError::Unauthorized);
        }
        Ok(
            r#"{"score":4,"justification":"j","evidence":["a verbatim quote from the paper"],"recommendations":["r"]}"#
                .to_owned(),
        )
    }
}

fn working() -> Fake {
    Fake {
        broken: Mutex::new(false),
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
            text: format!("secret text of {title}"),
        })
        .collect();
    document.paragraphs = document.sections.iter().map(|s| s.text.clone()).collect();
    document
}

fn setup() -> (tempfile::TempDir, std::path::PathBuf, Store, i64) {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("settings.db");
    let store = Store::open(&path).unwrap();
    accept_consent_with(&store).unwrap();
    let project = create_project(&store, "Thesis").unwrap();
    (dir, path, store, project)
}

async fn run(
    store: &Store,
    provider: &Fake,
    project: Option<i64>,
    label: Option<&str>,
) -> research_evaluator_lib::skill::run::RunReport {
    start_in_project_with(
        store,
        &EvaluationSession::default(),
        provider,
        document(),
        false,
        project.map(|id| ProjectBinding::new(id, label.map(str::to_owned))),
        &|_| {},
    )
    .await
    .unwrap()
}

fn count(path: &std::path::Path, table: &str) -> i64 {
    Connection::open(path)
        .unwrap()
        .query_row(&format!("SELECT COUNT(*) FROM {table}"), [], |row| {
            row.get(0)
        })
        .unwrap()
}

#[tokio::test]
async fn a_complete_run_in_a_project_adds_a_revision_with_persistence_off() {
    let (_dir, path, store, project) = setup();
    set_persist_evaluations_with(&store, false).unwrap();
    let report = run(&store, &working(), Some(project), Some("  first draft ")).await;
    assert!(report.overall.is_some() && report.save_error.is_none());
    assert_eq!(count(&path, "revisions"), 1);
    // The project's revision is not also written to the old table.
    assert_eq!(count(&path, "evaluations"), 0);
    let (label, file, hash, sections, overall): (String, String, String, String, f64) =
        Connection::open(&path)
            .unwrap()
            .query_row(
                "SELECT label, file_name, content_hash, section_hashes, overall FROM revisions",
                [],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?)),
            )
            .unwrap();
    assert_eq!(label, "first draft");
    assert_eq!(file, "thesis.docx");
    assert_eq!(hash.len(), 64);
    assert!(sections.contains("methodology"));
    assert!((overall - 4.0).abs() < 1e-6);
}

#[tokio::test]
async fn a_failed_or_partial_run_adds_none() {
    let (_dir, path, store, project) = setup();
    let provider = Fake {
        broken: Mutex::new(true),
    };
    let report = run(&store, &provider, Some(project), None).await;
    assert!(report.overall.is_none());
    assert_eq!(count(&path, "revisions"), 0);
}

#[tokio::test]
async fn no_evidence_or_document_text_is_stored() {
    let (_dir, path, store, project) = setup();
    run(&store, &working(), Some(project), None).await;
    let bytes = std::fs::read(&path).unwrap();
    for needle in [
        &b"a verbatim quote from the paper"[..],
        &b"secret text of"[..],
    ] {
        assert!(!bytes.windows(needle.len()).any(|w| w == needle));
    }
    let dump = store.dump_text().unwrap();
    assert!(!dump.contains("secret text"));
}

#[tokio::test]
async fn a_retried_step_updates_the_same_revision() {
    let (_dir, path, store, project) = setup();
    let session = EvaluationSession::default();
    let provider = Fake {
        broken: Mutex::new(true),
    };
    let first = start_in_project_with(
        &store,
        &session,
        &provider,
        document(),
        false,
        Some(ProjectBinding::new(project, Some("v1".to_owned()))),
        &|_| {},
    )
    .await
    .unwrap();
    assert!(first.overall.is_none());
    assert_eq!(count(&path, "revisions"), 0);

    // The failed step now works; the retry completes the run and stores it once.
    *provider.broken.lock().unwrap() = false;
    let second = retry_steps_with(&store, &session, &provider, &Step::ALL[3..])
        .await
        .unwrap();
    assert!(second.overall.is_some());
    assert_eq!(count(&path, "revisions"), 1);

    // Retrying a step of the stored run updates that revision and adds no other.
    let third = retry_steps_with(&store, &session, &provider, &[Step::Results])
        .await
        .unwrap();
    assert!(third.save_error.is_none());
    assert_eq!(count(&path, "revisions"), 1);
}

#[tokio::test]
async fn a_run_outside_a_project_still_follows_the_toggle() {
    let (_dir, path, store, _project) = setup();
    run(&store, &working(), None, None).await;
    assert_eq!(count(&path, "evaluations"), 0);
    assert_eq!(count(&path, "revisions"), 0);
    set_persist_evaluations_with(&store, true).unwrap();
    run(&store, &working(), None, None).await;
    assert_eq!(count(&path, "evaluations"), 1);
    assert_eq!(count(&path, "revisions"), 0);
}
