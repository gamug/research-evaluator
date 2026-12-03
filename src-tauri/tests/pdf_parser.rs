//! The PDF parser finds headings from text patterns and computes the metrics locally. The
//! fixtures are hand-built by `tests/fixtures/make_pdf_fixtures.py`.

use std::fs;
use std::path::{Path, PathBuf};

use research_evaluator_lib::parser::model::{FileKind, SectionKind};
use research_evaluator_lib::parser::pdf::parse_pdf;
use research_evaluator_lib::parser::{parse_document, ParseError};

fn fixture(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("fixtures")
        .join(name)
}

#[test]
fn pdf_fixture_yields_expected_sections() {
    let document = parse_pdf(&fixture("thesis_en.pdf")).unwrap();
    let kinds: Vec<SectionKind> = document.sections.iter().map(|s| s.kind).collect();
    assert_eq!(
        kinds,
        vec![
            SectionKind::Problem,
            SectionKind::Methodology,
            SectionKind::Results,
            SectionKind::Conclusions,
            SectionKind::Other,
        ]
    );
    let titles: Vec<&str> = document.sections.iter().map(|s| s.title.as_str()).collect();
    assert_eq!(titles[0], "1. Introduction");
    assert_eq!(titles[4], "References");
    assert_eq!(document.source, FileKind::Pdf);
}

#[test]
fn a_section_keeps_its_own_text_across_a_page_break() {
    let document = parse_pdf(&fixture("thesis_en.pdf")).unwrap();
    assert!(document.sections[0].text.contains("Sleep supports memory"));
    assert!(!document.sections[0].text.contains("Forty adults"));
    assert!(document.sections[2]
        .text
        .contains("Recall improved by 12 percent"));
}

#[test]
fn the_title_and_the_abstract_are_not_sections() {
    let document = parse_pdf(&fixture("thesis_en.pdf")).unwrap();
    assert!(document
        .sections
        .iter()
        .all(|s| !s.text.contains("measures how sleep changes recall")));
    assert!(document
        .paragraphs
        .iter()
        .any(|p| p.contains("measures how sleep changes recall")));
}

#[test]
fn metrics_count_pages_captions_citations_and_references() {
    let document = parse_pdf(&fixture("thesis_en.pdf")).unwrap();
    assert_eq!(document.pages, Some(2));
    assert_eq!(document.tables, 1);
    assert_eq!(document.figures, 1);
    // (Walker, 2017), [1] and [2, 3]; the reference list is not counted.
    assert_eq!(document.citations, 3);
    assert_eq!(document.references, 3);
}

#[test]
fn spanish_headings_and_accents_are_found() {
    let document = parse_pdf(&fixture("tesis_es.pdf")).unwrap();
    let kinds: Vec<SectionKind> = document.sections.iter().map(|s| s.kind).collect();
    assert_eq!(
        kinds,
        vec![
            SectionKind::Problem,
            SectionKind::Methodology,
            SectionKind::Results,
            SectionKind::Conclusions,
            SectionKind::Other,
        ]
    );
    assert_eq!(document.sections[0].title, "1. Introducción");
    assert_eq!(document.references, 1);
}

#[test]
fn unheaded_pdf_yields_no_sections() {
    let document = parse_pdf(&fixture("unheaded.pdf")).unwrap();
    assert!(document.sections.is_empty());
    assert!(!document.paragraphs.is_empty());
}

#[test]
fn a_sentence_that_starts_with_a_number_is_not_a_heading() {
    // "12 percent after a night of sleep" starts with a number but is a sentence.
    let document = parse_pdf(&fixture("thesis_en.pdf")).unwrap();
    assert!(document
        .sections
        .iter()
        .all(|s| !s.title.contains("percent")));
}

#[test]
fn a_file_that_is_not_a_pdf_is_reported() {
    let error = parse_pdf(&fixture("not_a_pdf.pdf")).unwrap_err();
    assert!(matches!(error, ParseError::NotAPdf), "got {error:?}");
}

#[test]
fn a_damaged_pdf_is_reported_and_does_not_panic() {
    let error = parse_pdf(&fixture("truncated.pdf")).unwrap_err();
    assert!(matches!(error, ParseError::Malformed(_)), "got {error:?}");
}

#[test]
fn a_missing_file_is_reported_with_its_path() {
    let error = parse_pdf(&fixture("does_not_exist.pdf")).unwrap_err();
    assert!(matches!(error, ParseError::Unreadable(_)), "got {error:?}");
    assert!(error.to_string().contains("does_not_exist.pdf"));
}

#[test]
fn parse_document_picks_the_parser_from_the_file_contents() {
    let pdf = parse_document(&fixture("thesis_en.pdf")).unwrap();
    assert_eq!(pdf.source, FileKind::Pdf);
    let docx = parse_document(&fixture("thesis_en.docx")).unwrap();
    assert_eq!(docx.source, FileKind::Docx);
    // A renamed file is still read as what it is.
    let temp = tempfile::tempdir().unwrap();
    let renamed = temp.path().join("report.docx");
    fs::copy(fixture("thesis_en.pdf"), &renamed).unwrap();
    assert_eq!(parse_document(&renamed).unwrap().source, FileKind::Pdf);
}

#[test]
fn parse_document_rejects_other_files_and_names_old_word_files() {
    let error = parse_document(&fixture("plain_text.docx")).unwrap_err();
    assert!(matches!(error, ParseError::Unsupported), "got {error:?}");
    let error = parse_document(&fixture("legacy_ole.docx")).unwrap_err();
    assert!(
        matches!(error, ParseError::LegacyOrProtected),
        "got {error:?}"
    );
}

#[test]
fn parse_document_makes_no_network_call() {
    // A guard on the parser sources: nothing under src/parser may touch the network or the
    // language-model module (adr-003). The parsing crates are reasoned about in adr-012.
    let folder = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("src")
        .join("parser");
    let forbidden = [
        "reqwest",
        "crate::llm",
        "TcpStream",
        "UdpSocket",
        "std::net",
        "hyper",
    ];
    for entry in fs::read_dir(folder).unwrap() {
        let path = entry.unwrap().path();
        let source = fs::read_to_string(&path).unwrap();
        for word in forbidden {
            assert!(!source.contains(word), "{} mentions {word}", path.display());
        }
    }
}

#[test]
fn tight_author_year_references_are_counted_separately() {
    let document = parse_pdf(&fixture("tight_layout.pdf")).unwrap();
    // Lee, Smith, Wu (which wraps onto a second line) and Jones.
    assert_eq!(document.references, 4);
}

#[test]
fn page_numbers_are_not_text() {
    let document = parse_pdf(&fixture("tight_layout.pdf")).unwrap();
    assert!(document
        .paragraphs
        .iter()
        .all(|p| p != "12" && !p.contains(" 12 ")));
}

#[test]
fn a_wrapped_sentence_that_starts_with_a_number_is_not_a_heading() {
    let document = parse_pdf(&fixture("tight_layout.pdf")).unwrap();
    let titles: Vec<&str> = document.sections.iter().map(|s| s.title.as_str()).collect();
    assert_eq!(
        titles,
        vec!["1. Introduction", "2. Methodology", "References"]
    );
    assert!(document.sections[1]
        .text
        .contains("3. Participants were recruited from the local university and signed up."));
}

#[test]
fn a_numbered_list_item_out_of_sequence_stays_text() {
    let document = parse_pdf(&fixture("tight_layout.pdf")).unwrap();
    assert!(document.sections[1]
        .text
        .contains("1. Open the settings window"));
}

#[test]
fn numbered_subsections_stay_inside_their_section() {
    let document = parse_pdf(&fixture("subsections.pdf")).unwrap();
    let titles: Vec<&str> = document.sections.iter().map(|s| s.title.as_str()).collect();
    assert_eq!(titles, vec!["1. Introduction", "2. Methodology"]);
    assert!(document.sections[0].text.contains("1.1 Background"));
    assert!(document.sections[1].text.contains("2.1 Participants"));
}
