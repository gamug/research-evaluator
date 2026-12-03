//! The name of an exported report: the `.pdf` extension, the refused names, the suggested unique
//! name, and the rule that an existing file is replaced only when the user agreed.

use research_evaluator_lib::commands::export::export_with;
use research_evaluator_lib::commands::report_name::{
    normalize_report_name, resolve_destination, suggest_report_name, FILE_EXISTS,
};

fn write_pdf(path: &std::path::Path) -> Result<(), String> {
    std::fs::write(path, b"%PDF-1.4 new").map_err(|e| e.to_string())
}

#[test]
fn default_name_has_the_date() {
    let dir = tempfile::tempdir().unwrap();
    assert_eq!(
        suggest_report_name(dir.path(), 2026, 3, 7),
        "report_2026_03_07.pdf"
    );
}

#[test]
fn suggested_name_skips_existing_files() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("report_2026_12_03.pdf"), b"x").unwrap();
    assert_eq!(
        suggest_report_name(dir.path(), 2026, 12, 3),
        "report_2026_12_03_2.pdf"
    );
    std::fs::write(dir.path().join("report_2026_12_03_2.pdf"), b"x").unwrap();
    assert_eq!(
        suggest_report_name(dir.path(), 2026, 12, 3),
        "report_2026_12_03_3.pdf"
    );
}

#[test]
fn a_missing_pdf_extension_is_added() {
    assert_eq!(normalize_report_name("thesis"), Ok("thesis.pdf".to_owned()));
    assert_eq!(
        normalize_report_name("  thesis  "),
        Ok("thesis.pdf".to_owned())
    );
}

#[test]
fn an_existing_pdf_extension_is_not_added_twice() {
    assert_eq!(
        normalize_report_name("thesis.pdf"),
        Ok("thesis.pdf".to_owned())
    );
    assert_eq!(
        normalize_report_name("Thesis.PDF"),
        Ok("Thesis.pdf".to_owned())
    );
}

#[test]
fn another_extension_is_kept_and_pdf_added() {
    assert_eq!(
        normalize_report_name("notes.docx"),
        Ok("notes.docx.pdf".to_owned())
    );
}

#[test]
fn invalid_characters_and_paths_are_refused() {
    for name in [
        "",
        "   ",
        ".pdf",
        "a<b",
        "a>b",
        "a:b",
        "a\"b",
        "a|b",
        "a?b",
        "a*b",
        "a/b",
        r"..\evil",
        r"C:\x\y.pdf",
        "tab\there",
        "dot.",
        "space .pdf",
    ] {
        assert!(normalize_report_name(name).is_err(), "{name:?}");
    }
}

#[test]
fn reserved_windows_names_are_refused() {
    for name in [
        "CON", "con.pdf", "Nul", "aux.txt", "COM1", "lpt9.pdf", "PRN.x.y",
    ] {
        assert!(normalize_report_name(name).is_err(), "{name}");
    }
    assert!(normalize_report_name("console").is_ok());
    assert!(normalize_report_name("COM10").is_ok());
}

#[test]
fn a_long_name_is_refused() {
    let at_limit = "a".repeat(116);
    assert_eq!(normalize_report_name(&at_limit).unwrap().len(), 120);
    assert!(normalize_report_name(&"a".repeat(117)).is_err());
}

#[test]
fn export_refuses_to_replace_a_file_unless_told() {
    let dir = tempfile::tempdir().unwrap();
    let existing = dir.path().join("report.pdf");
    std::fs::write(&existing, b"old").unwrap();
    let error = resolve_destination(dir.path(), "report", false).unwrap_err();
    assert_eq!(error, FILE_EXISTS);
    assert_eq!(std::fs::read(&existing).unwrap(), b"old");
}

#[test]
fn export_replaces_a_file_when_told() {
    let dir = tempfile::tempdir().unwrap();
    let existing = dir.path().join("report.pdf");
    std::fs::write(&existing, b"old").unwrap();
    let destination = resolve_destination(dir.path(), "report", true).unwrap();
    export_with(&destination, write_pdf).unwrap();
    assert_eq!(std::fs::read(&existing).unwrap(), b"%PDF-1.4 new");
}

#[test]
fn export_adds_the_extension_to_the_saved_file() {
    let dir = tempfile::tempdir().unwrap();
    let destination = resolve_destination(dir.path(), "my report", false).unwrap();
    export_with(&destination, write_pdf).unwrap();
    assert!(dir.path().join("my report.pdf").is_file());
    assert!(!dir.path().join("my report").exists());
}
