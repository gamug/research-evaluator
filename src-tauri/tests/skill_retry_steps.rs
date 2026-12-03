//! Retrying only the failed steps, the overall score of a partial run, a key revoked mid-run,
//! and the consent check every evaluation command makes first.

use std::sync::Mutex;
use std::time::Duration;

use research_evaluator_lib::commands::consent::accept_consent_with;
use research_evaluator_lib::commands::evaluation::{retry_steps_with, EvaluationSession};
use research_evaluator_lib::config::store::Store;
use research_evaluator_lib::llm::{CompletionRequest, LlmError, LlmProvider};
use research_evaluator_lib::parser::model::{Document, FileKind, Section, SectionKind};
use research_evaluator_lib::skill::run::{
    evaluate_document_with_delay, retry_steps_with_delay, StepError,
};
use research_evaluator_lib::skill::{ReportLanguage, Step};

/// Fails the listed steps with the given error while `broken` is true; records every call.
struct Fake {
    calls: Mutex<Vec<String>>,
    failing: Mutex<Vec<(&'static str, LlmError)>>,
}

impl Fake {
    fn new(failing: Vec<(&'static str, LlmError)>) -> Self {
        Self {
            calls: Mutex::new(Vec::new()),
            failing: Mutex::new(failing),
        }
    }
    fn heal(&self) {
        self.failing.lock().unwrap().clear();
    }
    fn calls(&self) -> Vec<String> {
        self.calls.lock().unwrap().clone()
    }
    fn reset(&self) {
        self.calls.lock().unwrap().clear();
    }
}

impl LlmProvider for Fake {
    async fn validate_key(&self, _key: &str) -> Result<(), LlmError> {
        Ok(())
    }
    async fn complete(&self, request: &CompletionRequest) -> Result<String, LlmError> {
        let payload: serde_json::Value = serde_json::from_str(&request.user).unwrap();
        let step = payload["step"].as_str().unwrap().to_owned();
        self.calls.lock().unwrap().push(step.clone());
        if let Some((_, error)) = self
            .failing
            .lock()
            .unwrap()
            .iter()
            .find(|(s, _)| *s == step)
        {
            return Err(error.clone());
        }
        Ok(format!(
            r#"{{"score":4,"justification":"justification of {step}","evidence":["q"],"recommendations":["r"]}}"#
        ))
    }
}

fn document() -> Document {
    let mut document = Document::new(FileKind::Docx);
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
    document
}

#[tokio::test]
async fn retry_reruns_only_the_failed_steps() {
    let provider = Fake::new(vec![("results", LlmError::Server(500))]);
    let first =
        evaluate_document_with_delay(&document(), &provider, ReportLanguage::En, Duration::ZERO)
            .await;
    assert_eq!(first.failed_steps(), vec![Step::Results]);

    provider.heal();
    provider.reset();
    let second = retry_steps_with_delay(
        &document(),
        &provider,
        ReportLanguage::En,
        first.clone(),
        &[Step::Results],
        Duration::ZERO,
    )
    .await;
    assert_eq!(provider.calls(), vec!["results"]);
    assert!(second.failed_steps().is_empty());
    // The steps that were not retried keep their earlier results.
    for step in [Step::Problem, Step::Methodology, Step::Consistency] {
        let before = &first.steps.iter().find(|(s, _)| *s == step).unwrap().1;
        let after = &second.steps.iter().find(|(s, _)| *s == step).unwrap().1;
        assert_eq!(before, after, "{step:?}");
    }
}

#[tokio::test]
async fn retrying_a_step_that_was_not_asked_for_does_not_touch_it() {
    let provider = Fake::new(vec![("results", LlmError::Server(500))]);
    let first =
        evaluate_document_with_delay(&document(), &provider, ReportLanguage::En, Duration::ZERO)
            .await;
    provider.heal();
    provider.reset();
    let second = retry_steps_with_delay(
        &document(),
        &provider,
        ReportLanguage::En,
        first,
        &[],
        Duration::ZERO,
    )
    .await;
    assert!(provider.calls().is_empty());
    assert_eq!(second.failed_steps(), vec![Step::Results]);
}

#[tokio::test]
async fn partial_run_has_no_overall_score() {
    let provider = Fake::new(vec![("methodology", LlmError::Server(500))]);
    let run =
        evaluate_document_with_delay(&document(), &provider, ReportLanguage::En, Duration::ZERO)
            .await;
    assert_eq!(run.overall_score(), None);
    provider.heal();
    let run = retry_steps_with_delay(
        &document(),
        &provider,
        ReportLanguage::En,
        run,
        &[Step::Methodology],
        Duration::ZERO,
    )
    .await;
    assert_eq!(run.overall_score(), Some(4.0));
}

#[tokio::test]
async fn a_missing_section_does_not_block_the_overall_score() {
    let mut doc = document();
    doc.sections.retain(|s| s.kind != SectionKind::Objectives);
    let provider = Fake::new(vec![]);
    let run =
        evaluate_document_with_delay(&doc, &provider, ReportLanguage::En, Duration::ZERO).await;
    assert!(run.failed_steps().is_empty());
    assert_eq!(run.overall_score(), Some(4.0));
}

#[tokio::test]
async fn an_empty_run_has_no_overall_score() {
    let provider = Fake::new(vec![]);
    let run = evaluate_document_with_delay(
        &Document::new(FileKind::Pdf),
        &provider,
        ReportLanguage::En,
        Duration::ZERO,
    )
    .await;
    assert_eq!(run.overall_score(), None);
}

#[tokio::test]
async fn key_revoked_mid_run_fails_remaining_steps_with_unauthorized() {
    let provider = Fake::new(vec![("methodology", LlmError::Unauthorized)]);
    let run =
        evaluate_document_with_delay(&document(), &provider, ReportLanguage::En, Duration::ZERO)
            .await;
    let result_of = |step| &run.steps.iter().find(|(s, _)| *s == step).unwrap().1;
    for step in [Step::Problem, Step::Objectives, Step::LiteratureReview] {
        assert!(result_of(step).is_ok(), "{step:?}");
    }
    for step in [
        Step::Methodology,
        Step::Results,
        Step::Conclusions,
        Step::Consistency,
    ] {
        assert_eq!(
            *result_of(step),
            Err(StepError::Llm(LlmError::Unauthorized)),
            "{step:?}"
        );
    }
    // The key is rejected once; no further call is wasted on it.
    assert_eq!(
        provider.calls(),
        vec!["problem", "objectives", "literature", "methodology"]
    );
    assert_eq!(run.overall_score(), None);
}

fn store_with_consent(accepted: bool) -> (tempfile::TempDir, Store) {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::open(&dir.path().join("settings.db")).unwrap();
    if accepted {
        accept_consent_with(&store).unwrap();
    }
    (dir, store)
}

#[tokio::test]
async fn evaluation_commands_refuse_without_consent() {
    let (_dir, store) = store_with_consent(false);
    let session = EvaluationSession::default();
    session.start(document(), ReportLanguage::En);
    let provider = Fake::new(vec![]);
    let error = retry_steps_with(&store, &session, &provider, &[Step::Results])
        .await
        .unwrap_err();
    assert!(error.to_lowercase().contains("consent"), "{error}");
    assert!(provider.calls().is_empty(), "nothing may be sent");
}

#[tokio::test]
async fn retry_without_an_evaluation_says_so() {
    let (_dir, store) = store_with_consent(true);
    let session = EvaluationSession::default();
    let provider = Fake::new(vec![]);
    let error = retry_steps_with(&store, &session, &provider, &[Step::Results])
        .await
        .unwrap_err();
    assert!(error.contains("no evaluation"), "{error}");
}

#[tokio::test]
async fn the_command_core_retries_and_keeps_the_session_for_the_next_retry() {
    let (_dir, store) = store_with_consent(true);
    let session = EvaluationSession::default();
    let provider = Fake::new(vec![("results", LlmError::Server(500))]);
    let first =
        evaluate_document_with_delay(&document(), &provider, ReportLanguage::En, Duration::ZERO)
            .await;
    session.start(document(), ReportLanguage::En);
    session.set_run(first);

    provider.heal();
    provider.reset();
    let report = retry_steps_with(&store, &session, &provider, &[Step::Results])
        .await
        .unwrap();
    assert_eq!(provider.calls(), vec!["results"]);
    assert_eq!(report.overall, Some(4.0));
    assert_eq!(report.steps.len(), 7);
    assert!(report.steps.iter().all(|s| s.error.is_none()));
    // A second retry still works: the session was put back.
    assert!(retry_steps_with(&store, &session, &provider, &[])
        .await
        .is_ok());
}

#[tokio::test]
async fn two_retries_at_once_are_refused() {
    let (_dir, store) = store_with_consent(true);
    let session = EvaluationSession::default();
    session.start(document(), ReportLanguage::En);
    assert!(session.try_lock_for_run());
    let provider = Fake::new(vec![]);
    let error = retry_steps_with(&store, &session, &provider, &[Step::Results])
        .await
        .unwrap_err();
    assert!(error.contains("already running"), "{error}");
    assert!(provider.calls().is_empty());
}

#[test]
fn steps_cross_the_command_boundary_under_the_contract_names() {
    let steps: Vec<Step> =
        serde_json::from_str(r#"["problem","literature","consistency"]"#).unwrap();
    assert_eq!(
        steps,
        vec![Step::Problem, Step::LiteratureReview, Step::Consistency]
    );
    assert_eq!(
        serde_json::to_string(&Step::LiteratureReview).unwrap(),
        "\"literature\""
    );
    assert!(serde_json::from_str::<Step>("\"nonsense\"").is_err());
}
