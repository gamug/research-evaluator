//! Evaluations are saved only when the setting is on, only when complete, and never with the
//! document's own words.

use research_evaluator_lib::commands::consent::accept_consent_with;
use research_evaluator_lib::commands::evaluation::{start_evaluation_with, EvaluationSession};
use research_evaluator_lib::config::history::{
    persist_evaluations_with, save_evaluation, save_if_enabled, set_persist_evaluations_with,
};
use research_evaluator_lib::config::store::Store;
use research_evaluator_lib::llm::{CompletionRequest, LlmError, LlmProvider};
use research_evaluator_lib::parser::model::{Document, FileKind, Section, SectionKind};
use research_evaluator_lib::skill::run::{evaluate_document_with_delay, RunReport};
use research_evaluator_lib::skill::ReportLanguage;
use std::time::Duration;

const QUOTE: &str = "A sentence copied word for word from the thesis";

struct Fake {
    fail: bool,
}

impl LlmProvider for Fake {
    async fn validate_key(&self, _key: &str) -> Result<(), LlmError> {
        Ok(())
    }
    async fn complete(&self, _request: &CompletionRequest) -> Result<String, LlmError> {
        if self.fail {
            return Err(LlmError::Other("no".to_owned()));
        }
        Ok(format!(
            r#"{{"score":4,"justification":"Clear aim.","evidence":["{QUOTE}"],"recommendations":["Add a table."]}}"#
        ))
    }
}

fn document() -> Document {
    let mut document = Document::new(FileKind::Docx);
    document.name = Some("thesis.docx".to_owned());
    document.sections.push(Section {
        kind: SectionKind::Problem,
        title: "Introduction".to_owned(),
        text: "The confidential body of the thesis.".to_owned(),
    });
    document
}

async fn report(fail: bool) -> RunReport {
    let doc = document();
    evaluate_document_with_delay(&doc, &Fake { fail }, ReportLanguage::En, Duration::ZERO)
        .await
        .report(&doc, ReportLanguage::En)
}

fn store() -> (tempfile::TempDir, Store) {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::open(&dir.path().join("settings.db")).unwrap();
    accept_consent_with(&store).unwrap();
    (dir, store)
}

#[tokio::test]
async fn nothing_is_stored_when_persistence_is_disabled() {
    let (_dir, store) = store();
    assert!(!persist_evaluations_with(&store), "off by default");
    let report = report(false).await;
    assert_eq!(
        save_if_enabled(&store, Some("thesis.docx"), &report),
        Ok(None)
    );
    assert_eq!(store.evaluation_count(), Ok(0));

    // Through the evaluation itself, with the setting off.
    let session = EvaluationSession::default();
    start_evaluation_with(&store, &session, &Fake { fail: false }, document(), false)
        .await
        .unwrap();
    assert_eq!(store.evaluation_count(), Ok(0));
}

#[tokio::test]
async fn evaluation_is_stored_when_enabled() {
    let (_dir, store) = store();
    set_persist_evaluations_with(&store, true).unwrap();
    let session = EvaluationSession::default();
    let result = start_evaluation_with(&store, &session, &Fake { fail: false }, document(), false)
        .await
        .unwrap();
    assert_eq!(result.save_error, None);
    assert_eq!(store.evaluation_count(), Ok(1));
    let dump = store.dump_text().unwrap();
    assert!(dump.contains("thesis.docx"));
    assert!(dump.contains("Clear aim."));
    assert!(dump.contains("Add a table."));

    set_persist_evaluations_with(&store, false).unwrap();
    start_evaluation_with(&store, &session, &Fake { fail: false }, document(), false)
        .await
        .unwrap();
    assert_eq!(
        store.evaluation_count(),
        Ok(1),
        "turning it off stops saving"
    );
}

#[tokio::test]
async fn stored_evaluation_excludes_the_document_text() {
    let (_dir, store) = store();
    let report = report(false).await;
    assert!(report.steps[0].result.as_ref().unwrap().evidence[0].contains(QUOTE));
    save_evaluation(&store, Some("thesis.docx"), &report).unwrap();
    let dump = store.dump_text().unwrap();
    assert!(
        !dump.contains(QUOTE),
        "the quote from the document is not stored"
    );
    assert!(!dump.contains("confidential body"));
    assert!(dump.contains("Clear aim."));
    // The report in memory still has its quotes: only the saved copy is stripped.
    assert!(report.steps[0].result.as_ref().unwrap().evidence[0].contains(QUOTE));
}

#[tokio::test]
async fn an_incomplete_evaluation_is_not_stored() {
    let (_dir, store) = store();
    set_persist_evaluations_with(&store, true).unwrap();
    let session = EvaluationSession::default();
    start_evaluation_with(&store, &session, &Fake { fail: true }, document(), false)
        .await
        .unwrap();
    assert_eq!(store.evaluation_count(), Ok(0));
}

#[test]
fn the_setting_is_off_unless_it_is_exactly_true() {
    let (_dir, store) = store();
    store.set("persist_evaluations", "yes").unwrap();
    assert!(!persist_evaluations_with(&store));
    set_persist_evaluations_with(&store, true).unwrap();
    assert!(persist_evaluations_with(&store));
    set_persist_evaluations_with(&store, false).unwrap();
    assert!(!persist_evaluations_with(&store));
}

#[test]
fn an_older_database_gains_the_evaluations_table_and_keeps_its_settings() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("settings.db");
    let old = Store::open_with_migrations(
        &path,
        &[(
            1,
            "CREATE TABLE IF NOT EXISTS settings (key TEXT PRIMARY KEY NOT NULL, value TEXT NOT NULL);",
        )],
    )
    .unwrap();
    old.set("consent_accepted", "true").unwrap();
    drop(old);
    let upgraded = Store::open(&path).unwrap();
    assert_eq!(
        upgraded.get("consent_accepted").unwrap().as_deref(),
        Some("true")
    );
    assert_eq!(upgraded.evaluation_count(), Ok(0));
}
