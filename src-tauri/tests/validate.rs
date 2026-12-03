//! Files are validated by their contents before they are parsed, and each failure has its own
//! user-facing reason (AC-FR005-01).

use std::path::{Path, PathBuf};

use research_evaluator_lib::parser::model::FileKind;
use research_evaluator_lib::parser::validate::validate_file;
use research_evaluator_lib::parser::ParseError;

fn fixture(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("fixtures")
        .join(name)
}

#[test]
fn renamed_text_file_is_unsupported() {
    assert_eq!(
        validate_file(&fixture("not_a_pdf.pdf")),
        Err(ParseError::Unsupported)
    );
}

#[test]
fn truncated_pdf_is_corrupt() {
    assert_eq!(
        validate_file(&fixture("truncated.pdf")),
        Err(ParseError::Corrupt)
    );
    assert_eq!(
        validate_file(&fixture("not_a_docx.docx")),
        Err(ParseError::Corrupt)
    );
}

#[test]
fn password_protected_pdf_is_encrypted() {
    assert_eq!(
        validate_file(&fixture("encrypted.pdf")),
        Err(ParseError::Encrypted)
    );
    // A protected Word file is an OLE container.
    assert_eq!(
        validate_file(&fixture("legacy_ole.docx")),
        Err(ParseError::Encrypted)
    );
}

#[test]
fn scanned_pdf_without_text_has_no_text() {
    assert_eq!(
        validate_file(&fixture("scanned.pdf")),
        Err(ParseError::NoText)
    );
}

#[test]
fn valid_files_return_their_kind() {
    assert_eq!(validate_file(&fixture("thesis_en.pdf")), Ok(FileKind::Pdf));
    assert_eq!(
        validate_file(&fixture("thesis_en.docx")),
        Ok(FileKind::Docx)
    );
}

#[test]
fn a_missing_file_is_unreadable() {
    assert!(matches!(
        validate_file(&fixture("nope.pdf")),
        Err(ParseError::Unreadable(_))
    ));
}

#[test]
fn every_reason_reads_as_a_sentence_without_internals() {
    for error in [
        ParseError::Unsupported,
        ParseError::Corrupt,
        ParseError::Encrypted,
        ParseError::NoText,
    ] {
        let text = error.to_string();
        assert!(text.ends_with('.'), "{text}");
        assert!(!text.contains("Error"), "{text}");
    }
}
