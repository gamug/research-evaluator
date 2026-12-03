//! Above the cap nothing is sent until the user confirms; below it the evaluation starts
//! directly; the cap is a setting that moves the threshold.

use std::sync::Mutex;

use research_evaluator_lib::commands::consent::accept_consent_with;
use research_evaluator_lib::commands::evaluation::{
    cost_cap_with, estimate_evaluation_with, set_cost_cap_with, start_evaluation_with,
    EvaluationSession,
};
use research_evaluator_lib::config::store::Store;
use research_evaluator_lib::llm::{CompletionRequest, LlmError, LlmProvider};
use research_evaluator_lib::parser::model::{Document, FileKind, Section, SectionKind};
use research_evaluator_lib::skill::ReportLanguage;

#[derive(Default)]
struct Fake {
    calls: Mutex<usize>,
}

impl Fake {
    fn calls(&self) -> usize {
        *self.calls.lock().unwrap()
    }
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

fn document(chars: usize) -> Document {
    let mut document = Document::new(FileKind::Docx);
    document.sections.push(Section {
        kind: SectionKind::Problem,
        title: "Introduction".to_owned(),
        text: "a".repeat(chars),
    });
    document
}

fn store() -> (tempfile::TempDir, Store) {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::open(&dir.path().join("settings.db")).unwrap();
    accept_consent_with(&store).unwrap();
    (dir, store)
}

/// A document whose estimate is above the default cap of 0.50 dollars: six sections of 1.5
/// million characters (about 450,000 tokens each with the margin, each within the context limit).
fn big_document() -> Document {
    let mut document = Document::new(FileKind::Docx);
    for kind in [
        SectionKind::Problem,
        SectionKind::Objectives,
        SectionKind::LiteratureReview,
        SectionKind::Methodology,
        SectionKind::Results,
        SectionKind::Conclusions,
    ] {
        document.sections.push(Section {
            kind,
            title: "Heading".to_owned(),
            text: "a".repeat(1_500_000),
        });
    }
    document
}

#[test]
fn estimate_above_the_cap_requires_confirmation() {
    let (_dir, store) = store();
    let estimate = estimate_evaluation_with(&store, &big_document()).unwrap();
    assert!(estimate.needs_confirmation, "{estimate:?}");
    assert_eq!(estimate.cap_usd, 0.5);
}

#[tokio::test]
async fn declining_makes_no_llm_call() {
    let (_dir, store) = store();
    let (session, provider) = (EvaluationSession::default(), Fake::default());
    let error = start_evaluation_with(
        &store,
        &session,
        &provider,
        big_document(),
        ReportLanguage::En,
        false,
    )
    .await
    .unwrap_err();
    assert!(error.contains("Confirmation is required"), "{error}");
    assert_eq!(provider.calls(), 0);
    // Nothing was started, so there is nothing to retry either.
    assert!(session.try_lock_for_run());
}

#[tokio::test]
async fn confirming_above_the_cap_runs_the_evaluation() {
    let (_dir, store) = store();
    let (session, provider) = (EvaluationSession::default(), Fake::default());
    let report = start_evaluation_with(
        &store,
        &session,
        &provider,
        big_document(),
        ReportLanguage::En,
        true,
    )
    .await
    .unwrap();
    assert_eq!(provider.calls(), 7);
    assert!(report.overall.is_some());
}

#[tokio::test]
async fn estimate_below_the_cap_starts_directly() {
    let (_dir, store) = store();
    let (session, provider) = (EvaluationSession::default(), Fake::default());
    let small = document(4_000);
    assert!(
        !estimate_evaluation_with(&store, &small)
            .unwrap()
            .needs_confirmation
    );
    start_evaluation_with(
        &store,
        &session,
        &provider,
        small,
        ReportLanguage::En,
        false,
    )
    .await
    .unwrap();
    assert_eq!(provider.calls(), 2);
}

#[test]
fn cap_setting_changes_the_confirmation_threshold() {
    let (_dir, store) = store();
    let small = document(4_000);
    assert!(
        !estimate_evaluation_with(&store, &small)
            .unwrap()
            .needs_confirmation
    );

    set_cost_cap_with(&store, 0.0).unwrap();
    assert_eq!(cost_cap_with(&store), 0.0);
    let estimate = estimate_evaluation_with(&store, &small).unwrap();
    assert!(estimate.needs_confirmation && estimate.cap_usd == 0.0);

    set_cost_cap_with(&store, 5.0).unwrap();
    assert!(
        !estimate_evaluation_with(&store, &big_document())
            .unwrap()
            .needs_confirmation
    );
}

#[test]
fn the_cap_has_a_default_and_rejects_unusable_values() {
    let (_dir, store) = store();
    assert_eq!(cost_cap_with(&store), 0.5);
    for bad in [-1.0, f64::NAN, f64::INFINITY, 5000.0] {
        assert!(set_cost_cap_with(&store, bad).is_err(), "{bad}");
    }
    assert_eq!(cost_cap_with(&store), 0.5);
    // A saved value that is not a number falls back to the default.
    store.set("cost_cap_usd", "lots").unwrap();
    assert_eq!(cost_cap_with(&store), 0.5);
}

#[tokio::test]
async fn estimate_and_start_refuse_without_consent() {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::open(&dir.path().join("settings.db")).unwrap();
    let (session, provider) = (EvaluationSession::default(), Fake::default());
    assert!(estimate_evaluation_with(&store, &document(10))
        .unwrap_err()
        .contains("Consent is required"));
    let error = start_evaluation_with(
        &store,
        &session,
        &provider,
        document(10),
        ReportLanguage::En,
        true,
    )
    .await
    .unwrap_err();
    assert!(error.contains("Consent is required"), "{error}");
    assert_eq!(provider.calls(), 0);
}

#[tokio::test]
async fn a_second_start_while_one_runs_is_refused() {
    let (_dir, store) = store();
    let (session, provider) = (EvaluationSession::default(), Fake::default());
    assert!(session.try_lock_for_run());
    let error = start_evaluation_with(
        &store,
        &session,
        &provider,
        document(100),
        ReportLanguage::En,
        false,
    )
    .await
    .unwrap_err();
    assert!(error.contains("already running"), "{error}");
    assert_eq!(provider.calls(), 0);
}
