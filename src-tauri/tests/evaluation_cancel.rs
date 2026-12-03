//! Cancelling through the command core: a run stops before its next step, the partial run stays
//! in the session so the cancelled steps can be retried, and a stale request cancels nothing.

use std::sync::{Arc, Mutex};

use research_evaluator_lib::commands::consent::accept_consent_with;
use research_evaluator_lib::commands::evaluation::{
    cancel_evaluation_with, retry_steps_with, start_evaluation_observed_with, EvaluationSession,
};
use research_evaluator_lib::config::store::Store;
use research_evaluator_lib::llm::{CompletionRequest, LlmError, LlmProvider};
use research_evaluator_lib::parser::model::{Document, FileKind, Section, SectionKind};
use research_evaluator_lib::skill::progress::{Progress, StepStatus};
use research_evaluator_lib::skill::{ReportLanguage, Step};

/// Asks the session to cancel while it is answering `cancel_on`.
struct Fake {
    session: Arc<EvaluationSession>,
    cancel_on: Mutex<Option<&'static str>>,
    calls: Mutex<Vec<String>>,
}

impl LlmProvider for Fake {
    async fn validate_key(&self, _key: &str) -> Result<(), LlmError> {
        Ok(())
    }
    async fn complete(&self, request: &CompletionRequest) -> Result<String, LlmError> {
        let payload: serde_json::Value = serde_json::from_str(&request.user).unwrap();
        let step = payload["step"].as_str().unwrap().to_owned();
        if *self.cancel_on.lock().unwrap() == Some(step.as_str()) {
            assert!(self.session.cancel_run(), "a run is going");
        }
        self.calls.lock().unwrap().push(step);
        Ok(
            r#"{"score":4,"justification":"j","evidence":["q"],"recommendations":["r"]}"#
                .to_owned(),
        )
    }
}

fn document() -> Document {
    let mut document = Document::new(FileKind::Docx);
    for kind in [
        SectionKind::Problem,
        SectionKind::Objectives,
        SectionKind::Results,
    ] {
        document.sections.push(Section {
            kind,
            title: "Heading".to_owned(),
            text: "text".to_owned(),
        });
    }
    document
}

fn store() -> (tempfile::TempDir, Store) {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::open(&dir.path().join("settings.db")).unwrap();
    accept_consent_with(&store).unwrap();
    (dir, store)
}

fn fake(session: &Arc<EvaluationSession>, cancel_on: Option<&'static str>) -> Fake {
    Fake {
        session: Arc::clone(session),
        cancel_on: Mutex::new(cancel_on),
        calls: Mutex::new(Vec::new()),
    }
}

#[tokio::test]
async fn cancelling_stops_the_run_and_the_rest_can_be_retried() {
    let (_dir, store) = store();
    let session = Arc::new(EvaluationSession::default());
    let provider = fake(&session, Some("problem"));
    let events: Mutex<Vec<Progress>> = Mutex::new(Vec::new());

    let report = start_evaluation_observed_with(
        &store,
        &session,
        &provider,
        document(),
        ReportLanguage::En,
        false,
        &|progress| events.lock().unwrap().push(progress),
    )
    .await
    .unwrap();

    assert_eq!(*provider.calls.lock().unwrap(), vec!["problem"]);
    assert_eq!(report.overall, None);
    let cancelled: Vec<Step> = events
        .lock()
        .unwrap()
        .iter()
        .filter(|p| p.status == StepStatus::Cancelled)
        .map(|p| p.step)
        .collect();
    assert_eq!(cancelled[0], Step::Objectives);
    assert!(report.steps[1].error.as_deref() == Some("Cancelled"));

    // The session is free again and keeps the partial run: retry the cancelled steps.
    *provider.cancel_on.lock().unwrap() = None;
    let retried = retry_steps_with(
        &store,
        &session,
        &provider,
        &[Step::Objectives, Step::Results, Step::Consistency],
    )
    .await
    .unwrap();
    assert!(retried.overall.is_some(), "{retried:?}");
    assert_eq!(
        provider.calls.lock().unwrap().len(),
        4,
        "problem was not rerun"
    );
}

#[test]
fn cancel_with_nothing_running_does_nothing() {
    let (_dir, store) = store();
    let session = EvaluationSession::default();
    assert_eq!(cancel_evaluation_with(&store, &session), Ok(false));
}

#[tokio::test]
async fn a_stale_cancel_does_not_stop_the_next_run() {
    let (_dir, store) = store();
    let session = Arc::new(EvaluationSession::default());
    assert_eq!(cancel_evaluation_with(&store, &session), Ok(false));
    let provider = fake(&session, None);
    let report = start_evaluation_observed_with(
        &store,
        &session,
        &provider,
        document(),
        ReportLanguage::En,
        false,
        &|_| {},
    )
    .await
    .unwrap();
    assert!(report.overall.is_some());
    assert_eq!(provider.calls.lock().unwrap().len(), 4);
}

#[test]
fn cancel_refuses_without_consent() {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::open(&dir.path().join("settings.db")).unwrap();
    let error = cancel_evaluation_with(&store, &EvaluationSession::default()).unwrap_err();
    assert!(error.contains("Consent is required"), "{error}");
}
