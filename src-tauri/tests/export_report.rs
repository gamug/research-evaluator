//! Exporting: the destination is checked, the PDF is written beside it and renamed when complete,
//! a failure leaves nothing behind, and only a complete evaluation is exported.

use research_evaluator_lib::commands::evaluation::EvaluationSession;
use research_evaluator_lib::commands::export::{export_with, report_data_with};
use research_evaluator_lib::llm::{CompletionRequest, LlmError, LlmProvider};
use research_evaluator_lib::parser::model::{Document, FileKind, Section, SectionKind};
use research_evaluator_lib::skill::run::evaluate_document_with_delay;
use research_evaluator_lib::skill::ReportLanguage;
use std::time::Duration;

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
        Ok(
            r#"{"score":4,"justification":"j","evidence":["q"],"recommendations":["r"]}"#
                .to_owned(),
        )
    }
}

fn document() -> Document {
    let mut document = Document::new(FileKind::Docx);
    document.name = Some("thesis.docx".to_owned());
    document.sections.push(Section {
        kind: SectionKind::Problem,
        title: "Introduction".to_owned(),
        text: "text".to_owned(),
    });
    document
}

async fn session_with_run(fail: bool) -> EvaluationSession {
    let session = EvaluationSession::default();
    let document = document();
    let run = evaluate_document_with_delay(
        &document,
        &Fake { fail },
        ReportLanguage::Es,
        Duration::ZERO,
    )
    .await;
    session.start(document, ReportLanguage::Es);
    session.set_run(run);
    session
}

fn write_pdf(path: &std::path::Path) -> Result<(), String> {
    std::fs::write(path, b"%PDF-1.4 test").map_err(|e| e.to_string())
}

#[test]
fn export_writes_the_file_and_leaves_no_temporary_file() {
    let dir = tempfile::tempdir().unwrap();
    let destination = dir.path().join("report.pdf");
    export_with(&destination, write_pdf).unwrap();
    assert_eq!(std::fs::read(&destination).unwrap(), b"%PDF-1.4 test");
    let names: Vec<_> = std::fs::read_dir(dir.path())
        .unwrap()
        .map(|e| e.unwrap().file_name())
        .collect();
    assert_eq!(names, vec![std::ffi::OsString::from("report.pdf")]);
}

#[test]
fn export_reports_an_unwritable_destination() {
    let dir = tempfile::tempdir().unwrap();

    let missing = dir.path().join("no-such-folder").join("report.pdf");
    let error = export_with(&missing, write_pdf).unwrap_err();
    assert!(error.contains("does not exist"), "{error}");

    let folder = dir.path().join("a.pdf");
    std::fs::create_dir(&folder).unwrap();
    let error = export_with(&folder, write_pdf).unwrap_err();
    assert!(error.contains("folder"), "{error}");

    let error = export_with(&dir.path().join("report.txt"), write_pdf).unwrap_err();
    assert!(error.contains(".pdf"), "{error}");

    // A destination that cannot be replaced is reported and the other file is untouched.
    let busy = dir.path().join("busy.pdf");
    std::fs::create_dir(&busy).unwrap();
    std::fs::write(busy.join("inside"), b"x").unwrap();
    assert!(export_with(&busy, write_pdf).is_err());
    assert!(busy.join("inside").exists());
}

#[test]
fn a_failed_print_leaves_nothing_and_keeps_an_existing_file() {
    let dir = tempfile::tempdir().unwrap();
    let destination = dir.path().join("report.pdf");
    std::fs::write(&destination, b"old report").unwrap();
    let error = export_with(&destination, |temporary| {
        std::fs::write(temporary, b"half").unwrap();
        Err("The report could not be written.".to_owned())
    })
    .unwrap_err();
    assert!(error.contains("could not be written"));
    assert_eq!(std::fs::read(&destination).unwrap(), b"old report");
    assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 1);
}

#[test]
fn an_uppercase_extension_is_accepted() {
    let dir = tempfile::tempdir().unwrap();
    export_with(&dir.path().join("REPORT.PDF"), write_pdf).unwrap();
}

#[test]
fn nothing_to_export_without_an_evaluation() {
    let error = report_data_with(&EvaluationSession::default()).unwrap_err();
    assert!(error.contains("no evaluation"), "{error}");
}

#[tokio::test]
async fn an_incomplete_evaluation_is_not_exported() {
    let session = session_with_run(true).await;
    let error = report_data_with(&session).unwrap_err();
    assert!(error.contains("not complete"), "{error}");
}

#[tokio::test]
async fn a_complete_evaluation_gives_the_report_data() {
    let data = report_data_with(&session_with_run(false).await).unwrap();
    assert_eq!(data.file_name.as_deref(), Some("thesis.docx"));
    assert_eq!(data.provider, "DeepSeek");
    assert_eq!(data.payload.language, "es");
    assert_eq!(data.payload.overall, Some(4.0));
    let json = serde_json::to_value(&data).unwrap();
    assert_eq!(json["file_name"], "thesis.docx");
}
