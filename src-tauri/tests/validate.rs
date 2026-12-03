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

#[test]
fn a_paper_that_mentions_the_encrypt_entry_is_not_encrypted() {
    assert_eq!(
        validate_file(&fixture("mentions_encrypt.pdf")),
        Ok(FileKind::Pdf)
    );
}

#[test]
fn an_oversized_file_is_not_read_into_memory() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("big.pdf");
    let mut file = std::fs::File::create(&path).unwrap();
    std::io::Write::write_all(
        &mut file,
        b"%PDF-1.4
",
    )
    .unwrap();
    file.set_len(65 * 1024 * 1024).unwrap();
    // A PDF header followed by zeros, over the size limit.
    assert_eq!(validate_file(&path), Err(ParseError::Corrupt));
}
