//! A run reports each step as it goes and stops before the next step once it is cancelled.

use std::sync::Mutex;
use std::time::Duration;

use research_evaluator_lib::llm::{CompletionRequest, LlmError, LlmProvider};
use research_evaluator_lib::parser::model::{Document, FileKind, Section, SectionKind};
use research_evaluator_lib::skill::progress::{
    CancelToken, Observer, Progress, StepStatus, PROGRESS_EVENT,
};
use research_evaluator_lib::skill::run::{
    evaluate_document_observed, retry_steps_observed, StepError,
};
use research_evaluator_lib::skill::{ReportLanguage, Step};

/// Answers every step; cancels `token` when it is asked for `cancel_on`; fails `fail`.
struct Fake {
    calls: Mutex<Vec<String>>,
    token: CancelToken,
    cancel_on: Option<&'static str>,
    fail: Option<&'static str>,
}

impl Fake {
    fn new(token: &CancelToken) -> Self {
        Self {
            calls: Mutex::new(Vec::new()),
            token: token.clone(),
            cancel_on: None,
            fail: None,
        }
    }
    fn calls(&self) -> Vec<String> {
        self.calls.lock().unwrap().clone()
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
        if self.cancel_on == Some(step.as_str()) {
            self.token.cancel();
        }
        if self.fail == Some(step.as_str()) {
            return Err(LlmError::Other("no".to_owned()));
        }
        Ok(
            r#"{"score":4,"justification":"j","evidence":["q"],"recommendations":["r"]}"#
                .to_owned(),
        )
    }
}

fn document(kinds: &[SectionKind]) -> Document {
    let mut document = Document::new(FileKind::Docx);
    document.sections = kinds
        .iter()
        .map(|kind| Section {
            kind: *kind,
            title: "Heading".to_owned(),
            text: "text".to_owned(),
        })
        .collect();
    document
}

const ALL_SECTIONS: [SectionKind; 6] = [
    SectionKind::Problem,
    SectionKind::Objectives,
    SectionKind::LiteratureReview,
    SectionKind::Methodology,
    SectionKind::Results,
    SectionKind::Conclusions,
];

fn observe<'a>(record: &'a (dyn Fn(Progress) + Sync), token: &CancelToken) -> Observer<'a> {
    Observer {
        progress: record,
        cancel: token.clone(),
    }
}

/// Collects what a run reports.
#[derive(Default)]
struct Events(Mutex<Vec<(Step, StepStatus)>>);

impl Events {
    fn recorder(&self) -> impl Fn(Progress) + Sync + '_ {
        move |progress| {
            self.0
                .lock()
                .unwrap()
                .push((progress.step, progress.status));
        }
    }
    fn all(&self) -> Vec<(Step, StepStatus)> {
        self.0.lock().unwrap().clone()
    }
}

#[tokio::test]
async fn progress_events_follow_step_order() {
    let token = CancelToken::default();
    let (events, provider) = (Events::default(), Fake::new(&token));
    evaluate_document_observed(
        &document(&ALL_SECTIONS),
        &provider,
        ReportLanguage::En,
        Duration::ZERO,
        &observe(&events.recorder(), &token),
    )
    .await;

    let all = events.all();
    let (pending, rest) = all.split_at(7);
    assert_eq!(
        pending,
        Step::ALL
            .iter()
            .map(|step| (*step, StepStatus::Pending))
            .collect::<Vec<_>>()
    );
    let expected: Vec<_> = Step::ALL
        .iter()
        .flat_map(|step| [(*step, StepStatus::Running), (*step, StepStatus::Done)])
        .collect();
    assert_eq!(rest, expected);
}

#[tokio::test]
async fn a_missing_section_is_done_without_running_and_a_failure_is_failed() {
    let token = CancelToken::default();
    let (events, mut provider) = (Events::default(), Fake::new(&token));
    provider.fail = Some("problem");
    evaluate_document_observed(
        &document(&[SectionKind::Problem]),
        &provider,
        ReportLanguage::En,
        Duration::ZERO,
        &observe(&events.recorder(), &token),
    )
    .await;
    let all = events.all();
    assert!(all.contains(&(Step::Problem, StepStatus::Failed)));
    assert!(all.contains(&(Step::Objectives, StepStatus::Done)));
    assert!(!all.contains(&(Step::Objectives, StepStatus::Running)));
}

#[tokio::test]
async fn cancel_stops_before_the_next_step() {
    let token = CancelToken::default();
    let (events, mut provider) = (Events::default(), Fake::new(&token));
    provider.cancel_on = Some("objectives");
    let run = evaluate_document_observed(
        &document(&ALL_SECTIONS),
        &provider,
        ReportLanguage::En,
        Duration::ZERO,
        &observe(&events.recorder(), &token),
    )
    .await;

    // The step that was already sent finishes; no later step is sent.
    assert_eq!(provider.calls(), vec!["problem", "objectives"]);
    assert!(run.steps[0].1.is_ok() && run.steps[1].1.is_ok());
    for (_, result) in &run.steps[2..] {
        assert_eq!(*result, Err(StepError::Cancelled));
    }
    assert_eq!(
        run.overall_score(),
        None,
        "a cancelled run is not a final result"
    );
    let all = events.all();
    for step in &Step::ALL[2..] {
        assert!(all.contains(&(*step, StepStatus::Cancelled)), "{step:?}");
        assert!(!all.contains(&(*step, StepStatus::Running)), "{step:?}");
    }
}

#[tokio::test]
async fn a_run_cancelled_before_it_starts_makes_no_call() {
    let token = CancelToken::default();
    token.cancel();
    let (events, provider) = (Events::default(), Fake::new(&token));
    let run = evaluate_document_observed(
        &document(&ALL_SECTIONS),
        &provider,
        ReportLanguage::En,
        Duration::ZERO,
        &observe(&events.recorder(), &token),
    )
    .await;
    assert!(provider.calls().is_empty());
    // Six sections were cancelled; the consistency step has nothing to read, so it is not found.
    assert_eq!(run.failed_steps().len(), 6);
    assert_eq!(run.steps[6].1, Err(StepError::NotFound));
}

#[tokio::test]
async fn the_cancelled_steps_can_be_retried_and_only_they_run() {
    let token = CancelToken::default();
    let (events, mut provider) = (Events::default(), Fake::new(&token));
    provider.cancel_on = Some("objectives");
    let doc = document(&ALL_SECTIONS);
    let first = evaluate_document_observed(
        &doc,
        &provider,
        ReportLanguage::En,
        Duration::ZERO,
        &observe(&events.recorder(), &token),
    )
    .await;

    token.reset();
    provider.cancel_on = None;
    let again = first.failed_steps();
    let retry_events = Events::default();
    let second = retry_steps_observed(
        &doc,
        &provider,
        ReportLanguage::En,
        first,
        &again,
        Duration::ZERO,
        &observe(&retry_events.recorder(), &token),
    )
    .await;

    assert!(second.failed_steps().is_empty());
    assert!(second.overall_score().is_some());
    // Steps that kept their result are not reported again.
    assert!(retry_events
        .all()
        .iter()
        .all(|(step, _)| *step != Step::Problem && *step != Step::Objectives));
}

#[test]
fn the_event_name_and_the_payload_are_what_the_frontend_listens_for() {
    assert_eq!(PROGRESS_EVENT, "evaluation://progress");
    let payload = serde_json::to_value(Progress {
        step: Step::LiteratureReview,
        status: StepStatus::Running,
    })
    .unwrap();
    assert_eq!(
        payload,
        serde_json::json!({"step": "literature", "status": "running"})
    );
}

#[tokio::test]
async fn the_report_carries_the_metrics_and_the_language() {
    let token = CancelToken::default();
    let provider = Fake::new(&token);
    let doc = document(&ALL_SECTIONS);
    let run = evaluate_document_observed(
        &doc,
        &provider,
        ReportLanguage::Es,
        Duration::ZERO,
        &Observer::silent(),
    )
    .await;
    let json = serde_json::to_value(run.report(&doc, ReportLanguage::Es)).unwrap();
    assert_eq!(json["language"], "es");
    assert_eq!(json["metrics"]["sections"], 6);
    assert_eq!(json["metrics"]["approximate"], false);
    assert_eq!(json["steps"][2]["step"], "literature");
    assert_eq!(json["overall"], 4.0);
}
