//! The language setting reaches every request: the system prompt ends with the instruction to
//! write in the configured language, and a change applies to the next evaluation.

use std::sync::Mutex;

use research_evaluator_lib::commands::consent::accept_consent_with;
use research_evaluator_lib::commands::evaluation::{
    report_language_with, retry_steps_with, set_report_language_with, start_evaluation_with,
    EvaluationSession,
};
use research_evaluator_lib::config::store::Store;
use research_evaluator_lib::llm::{CompletionRequest, LlmError, LlmProvider};
use research_evaluator_lib::parser::model::{Document, FileKind, Section, SectionKind};
use research_evaluator_lib::skill::run::system_prompt;
use research_evaluator_lib::skill::{ReportLanguage, Step};

#[derive(Default)]
struct Recorder {
    requests: Mutex<Vec<CompletionRequest>>,
    fail_problem_once: Mutex<bool>,
}

impl Recorder {
    fn take(&self) -> Vec<CompletionRequest> {
        std::mem::take(&mut *self.requests.lock().unwrap())
    }
}

impl LlmProvider for Recorder {
    async fn validate_key(&self, _key: &str) -> Result<(), LlmError> {
        Ok(())
    }
    async fn complete(&self, request: &CompletionRequest) -> Result<String, LlmError> {
        self.requests.lock().unwrap().push(request.clone());
        let mut fail = self.fail_problem_once.lock().unwrap();
        if *fail && request.user.contains(r#""step":"problem""#) {
            *fail = false;
            return Err(LlmError::Other("no".to_owned()));
        }
        Ok(
            r#"{"score":4,"justification":"j","evidence":["q"],"recommendations":["r"]}"#
                .to_owned(),
        )
    }
}

fn document() -> Document {
    let mut document = Document::new(FileKind::Docx);
    document.sections.push(Section {
        kind: SectionKind::Problem,
        title: "Introduction".to_owned(),
        text: "text".to_owned(),
    });
    document
}

fn store() -> (tempfile::TempDir, Store) {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::open(&dir.path().join("settings.db")).unwrap();
    accept_consent_with(&store).unwrap();
    (dir, store)
}

#[test]
fn system_prompt_includes_the_configured_language() {
    for step in Step::ALL {
        let english = system_prompt(step, ReportLanguage::En);
        let spanish = system_prompt(step, ReportLanguage::Es);
        assert!(
            english.ends_with("Write the justification and recommendations in English."),
            "{step:?}"
        );
        assert!(
            spanish.ends_with("Write the justification and recommendations in Spanish."),
            "{step:?}"
        );
        // The instructions stay in English whatever the language (adr-002).
        assert!(spanish.contains("Write `justification` and `recommendations` in `es`"));
    }
}

#[tokio::test]
async fn changing_the_language_changes_later_requests() {
    let (_dir, store) = store();
    let (session, provider) = (EvaluationSession::default(), Recorder::default());

    assert_eq!(
        report_language_with(&store),
        ReportLanguage::En,
        "the default"
    );
    start_evaluation_with(&store, &session, &provider, document(), false)
        .await
        .unwrap();
    let first = provider.take();
    assert!(!first.is_empty());
    assert!(first.iter().all(|r| r.system.ends_with("in English.")));

    set_report_language_with(&store, "es").unwrap();
    start_evaluation_with(&store, &session, &provider, document(), false)
        .await
        .unwrap();
    let second = provider.take();
    assert!(second.iter().all(|r| r.system.ends_with("in Spanish.")));
    assert!(second
        .iter()
        .all(|r| r.user.contains(r#""report_language":"es""#)));
}

#[tokio::test]
async fn a_retry_keeps_the_language_of_its_evaluation() {
    let (_dir, store) = store();
    let (session, provider) = (EvaluationSession::default(), Recorder::default());
    *provider.fail_problem_once.lock().unwrap() = true;
    // A non-retried error, so the step fails and can be retried by hand.
    let report = start_evaluation_with(&store, &session, &provider, document(), false)
        .await
        .unwrap();
    assert_eq!(report.language, "en");
    provider.take();

    // The setting changes while the evaluation is open: the retry still writes in English, so
    // one report is never half in each language.
    set_report_language_with(&store, "es").unwrap();
    retry_steps_with(
        &store,
        &session,
        &provider,
        &[Step::Problem, Step::Consistency],
    )
    .await
    .unwrap();
    let requests = provider.take();
    assert!(!requests.is_empty());
    assert!(requests.iter().all(|r| r.system.ends_with("in English.")));
}

#[test]
fn the_language_setting_has_a_default_and_rejects_unknown_values() {
    let (_dir, store) = store();
    assert_eq!(report_language_with(&store), ReportLanguage::En);
    assert!(set_report_language_with(&store, "fr").is_err());
    assert!(set_report_language_with(&store, "English").is_err());
    assert_eq!(report_language_with(&store), ReportLanguage::En);
    store.set("language", "klingon").unwrap();
    assert_eq!(report_language_with(&store), ReportLanguage::En);
    set_report_language_with(&store, "es").unwrap();
    assert_eq!(report_language_with(&store), ReportLanguage::Es);
}
