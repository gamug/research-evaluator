//! `inspect_file` reports the kind of a valid file and the plain reason for an invalid one.

use std::path::{Path, PathBuf};

use research_evaluator_lib::commands::evaluation::inspect_file_with;

fn fixture(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("fixtures")
        .join(name)
}

#[test]
fn valid_files_report_their_kind() {
    assert_eq!(inspect_file_with(&fixture("thesis_en.pdf")), Ok("pdf"));
    assert_eq!(inspect_file_with(&fixture("thesis_en.docx")), Ok("docx"));
}

#[test]
fn invalid_files_report_a_reason() {
    let reason = inspect_file_with(&fixture("scanned.pdf")).unwrap_err();
    assert!(reason.contains("no text"), "{reason}");
    let reason = inspect_file_with(&fixture("not_a_pdf.pdf")).unwrap_err();
    assert!(reason.contains("Only PDF and Word"), "{reason}");
}
