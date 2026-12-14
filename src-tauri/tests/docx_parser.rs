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

fn titles(document: &research_evaluator_lib::parser::model::Document) -> Vec<(SectionKind, &str)> {
    document
        .sections
        .iter()
        .map(|s| (s.kind, s.title.as_str()))
        .collect()
}

#[test]
fn a_file_with_no_heading_styles_is_read_by_its_heading_names() {
    let document = parse_docx(&fixture("no_headings.docx")).unwrap();
    assert_eq!(
        titles(&document),
        vec![
            (SectionKind::Problem, "Introduction"),
            (SectionKind::Methodology, "Methodology"),
        ]
    );
    assert_eq!(document.sections[1].text, "Only normal paragraphs.");
    // a line read as a heading is not also a body paragraph, as in a PDF
    assert_eq!(document.paragraphs.len(), 2);
}

#[test]
fn an_unstyled_proposal_gets_its_sections_and_references() {
    let document = parse_docx(&fixture("unstyled_es.docx")).unwrap();
    assert_eq!(
        titles(&document),
        vec![
            (SectionKind::Problem, "Planteamiento del problema"),
            (SectionKind::Objectives, "Objetivo general"),
            (SectionKind::Methodology, "Metolodologia"),
            (SectionKind::Other, "Referencias"),
        ]
    );
    // a sentence that mentions "resultados" is not a heading
    assert!(document.sections[1]
        .text
        .contains("Los resultados se miden"));
    assert_eq!(document.preamble, vec!["Propuesta".to_owned()]);
    assert_eq!(document.references, 1);
}

#[test]
fn a_file_with_a_heading_style_keeps_plain_lines_as_text() {
    let document = parse_docx(&fixture("mixed_headings.docx")).unwrap();
    assert_eq!(
        titles(&document),
        vec![(SectionKind::Problem, "Introduction")]
    );
    assert!(document.sections[0].text.contains("Methodology"));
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
    // With no heading at all, styled or named, every paragraph is preamble.
    let flat = parse_docx(&fixture("plain_prose.docx")).unwrap();
    assert!(flat.sections.is_empty());
    assert_eq!(flat.preamble, flat.paragraphs);
}

#[test]
fn a_contents_line_with_a_page_number_opens_no_section() {
    let document = parse_docx(&fixture("unstyled_contents.docx")).unwrap();
    assert_eq!(
        titles(&document),
        vec![
            (SectionKind::Problem, "Introducción"),
            (SectionKind::Methodology, "Metodología"),
        ]
    );
}

#[test]
fn a_typed_numbered_list_stays_inside_its_section() {
    let document = parse_docx(&fixture("unstyled_list.docx")).unwrap();
    assert_eq!(
        titles(&document),
        vec![(SectionKind::Methodology, "Metodología")]
    );
    assert!(document.sections[0].text.contains("2. Prototipado"));
}

#[test]
fn in_a_file_with_numbered_headings_an_unknown_numbered_title_ends_a_section() {
    let document = parse_docx(&fixture("unstyled_numbered.docx")).unwrap();
    assert_eq!(
        titles(&document),
        vec![
            (SectionKind::Problem, "1. Introducción"),
            (SectionKind::Other, "2. Presupuesto"),
        ]
    );
}
