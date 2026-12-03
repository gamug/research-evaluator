//! The DOCX parser reads heading styles from the document XML and produces the section model.

use std::path::{Path, PathBuf};

use research_evaluator_lib::parser::docx::parse_docx;
use research_evaluator_lib::parser::model::{FileKind, SectionKind};
use research_evaluator_lib::parser::ParseError;

fn fixture(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("fixtures")
        .join(name)
}

#[test]
fn docx_fixture_yields_expected_sections() {
    let document = parse_docx(&fixture("thesis_en.docx")).unwrap();
    let kinds: Vec<SectionKind> = document.sections.iter().map(|s| s.kind).collect();
    assert_eq!(
        kinds,
        vec![
            SectionKind::Problem,
            SectionKind::Objectives,
            SectionKind::LiteratureReview,
            SectionKind::Methodology,
            SectionKind::Results,
            SectionKind::Conclusions,
            SectionKind::Other,
        ]
    );
    let titles: Vec<&str> = document.sections.iter().map(|s| s.title.as_str()).collect();
    assert_eq!(titles[0], "1. Introduction");
    assert_eq!(titles[6], "References");
    assert_eq!(document.source, FileKind::Docx);
}

#[test]
fn a_section_keeps_its_text_and_its_subsections() {
    let document = parse_docx(&fixture("thesis_en.docx")).unwrap();
    let literature = &document.sections[2];
    assert!(literature.text.contains("Many authors wrote about things."));
    assert!(
        literature.text.contains("3.1 Prior Work"),
        "a deeper heading stays inside its section: {}",
        literature.text
    );
    assert!(literature.text.contains("Jones et al., 2019 measured"));
    assert!(!literature.text.contains("We measured things"));
}

#[test]
fn the_title_and_the_abstract_are_not_sections() {
    let document = parse_docx(&fixture("thesis_en.docx")).unwrap();
    assert!(document
        .sections
        .iter()
        .all(|s| !s.text.contains("This abstract is not a section")));
    assert!(document
        .paragraphs
        .iter()
        .any(|p| p == "This abstract is not a section."));
}

#[test]
fn metrics_count_tables_figures_citations_references_and_pages() {
    let document = parse_docx(&fixture("thesis_en.docx")).unwrap();
    assert_eq!(document.tables, 1);
    assert_eq!(document.figures, 1);
    // [1], (Smith, 2020) and [2, 3]. A bare "Jones et al., 2019" and the reference list are not
    // counted.
    assert_eq!(document.citations, 3);
    assert_eq!(document.references, 3);
    assert_eq!(document.pages, Some(7));
}

#[test]
fn table_cells_are_not_paragraphs() {
    let document = parse_docx(&fixture("thesis_en.docx")).unwrap();
    assert!(document
        .paragraphs
        .iter()
        .all(|p| p != "Group" && p != "3.2"));
}

#[test]
fn spanish_headings_with_localized_styles_and_decomposed_accents_are_found() {
    let document = parse_docx(&fixture("tesis_es.docx")).unwrap();
    let kinds: Vec<SectionKind> = document.sections.iter().map(|s| s.kind).collect();
    assert_eq!(
        kinds,
        vec![
            SectionKind::Problem,
            SectionKind::Objectives,
            SectionKind::LiteratureReview,
            SectionKind::Methodology,
            SectionKind::Results,
            SectionKind::Conclusions,
            SectionKind::Other,
        ]
    );
    assert_eq!(document.references, 1);
    assert_eq!(document.citations, 2);
}

#[test]
fn headings_marked_only_by_an_outline_level_are_found() {
    let document = parse_docx(&fixture("outline_headings.docx")).unwrap();
    let kinds: Vec<SectionKind> = document.sections.iter().map(|s| s.kind).collect();
    assert_eq!(kinds, vec![SectionKind::Problem, SectionKind::Results]);
}

#[test]
fn docx_without_headings_yields_no_sections() {
    let document = parse_docx(&fixture("no_headings.docx")).unwrap();
    assert!(document.sections.is_empty());
    assert_eq!(document.paragraphs.len(), 4);
}

#[test]
fn a_zip_that_is_not_a_docx_is_reported() {
    let error = parse_docx(&fixture("not_a_docx.docx")).unwrap_err();
    assert!(matches!(error, ParseError::NotADocx), "got {error:?}");
}

#[test]
fn a_file_that_is_not_a_zip_is_reported() {
    let error = parse_docx(&fixture("plain_text.docx")).unwrap_err();
    assert!(matches!(error, ParseError::NotADocx), "got {error:?}");
}

#[test]
fn a_missing_file_is_reported_with_its_path() {
    let error = parse_docx(&fixture("does_not_exist.docx")).unwrap_err();
    assert!(matches!(error, ParseError::Unreadable(_)), "got {error:?}");
    assert!(error.to_string().contains("does_not_exist.docx"));
}

#[test]
fn a_heading_that_holds_a_text_box_stays_a_heading() {
    let document = parse_docx(&fixture("word_shapes.docx")).unwrap();
    assert_eq!(document.sections.len(), 1, "{:?}", document.sections);
    assert_eq!(document.sections[0].title, "1. Introduction");
    assert_eq!(document.sections[0].kind, SectionKind::Problem);
    assert!(!document.sections[0].text.contains("Boxed note"));
    assert!(!document.paragraphs.iter().any(|p| p == "Boxed note"));
}

#[test]
fn one_picture_counts_once_even_with_a_fallback() {
    let document = parse_docx(&fixture("word_shapes.docx")).unwrap();
    assert_eq!(document.figures, 1);
}

#[test]
fn an_unstyled_references_paragraph_starts_the_reference_list() {
    let document = parse_docx(&fixture("word_shapes.docx")).unwrap();
    assert_eq!(document.references, 2);
    assert_eq!(document.citations, 0);
}

#[test]
fn an_old_binary_word_file_gets_its_own_message() {
    let error = parse_docx(&fixture("legacy_ole.docx")).unwrap_err();
    assert!(
        matches!(error, ParseError::LegacyOrProtected),
        "got {error:?}"
    );
    assert!(error.to_string().contains("password"));
}

#[test]
fn text_before_the_first_heading_is_kept_in_the_preamble() {
    let document = parse_docx(&fixture("thesis_en.docx")).unwrap();
    assert!(document
        .preamble
        .iter()
        .any(|p| p == "This abstract is not a section."));
    assert!(document.preamble.len() < document.paragraphs.len());
    // With no headings at all, every paragraph is preamble.
    let flat = parse_docx(&fixture("no_headings.docx")).unwrap();
    assert_eq!(flat.preamble, flat.paragraphs);
}
