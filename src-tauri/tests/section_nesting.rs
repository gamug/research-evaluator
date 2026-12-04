//! A known heading below an unknown chapter heading is still a section, and a step reads every
//! section of its kind (FR-004, WI-048). The fixture follows a real thesis: the literature review
//! is "MARCO CONCEPTUAL" and "ESTADO DEL ARTE", both one level below "MARCO REFERENCIAL", and the
//! problem is stated in "INTRODUCCIÓN" and again in "PLANTEAMIENTO DEL PROBLEMA".
//!
//! These tests fail today. They are ignored so the integration branch stays green; TASK-107 and TASK-108 remove
//! the `ignore` attributes and make them pass.

use std::path::{Path, PathBuf};

use research_evaluator_lib::parser::docx::parse_docx;
use research_evaluator_lib::parser::model::{SectionKind, SectionPresence};

fn fixture() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("fixtures")
        .join("nested_known_headings.docx")
}

fn found_text(
    document: &research_evaluator_lib::parser::model::Document,
    kind: SectionKind,
) -> String {
    match document.section(kind) {
        SectionPresence::Found(section) => section.text.clone(),
        SectionPresence::NotFound => String::new(),
    }
}

#[test]
#[ignore = "WI-048 TASK-107: a known heading below an unknown chapter heading is not a section yet"]
fn a_known_heading_below_an_unknown_chapter_heading_is_a_section() {
    let document = parse_docx(&fixture()).unwrap();
    assert!(
        matches!(
            document.section(SectionKind::LiteratureReview),
            SectionPresence::Found(_)
        ),
        "the literature review must be found; the sections were: {:?}",
        document
            .sections
            .iter()
            .map(|s| (s.kind, s.title.as_str()))
            .collect::<Vec<_>>()
    );
}

#[test]
#[ignore = "WI-048 TASK-107 and TASK-108: the literature review is not found, and a step reads only the first section of its kind"]
fn the_literature_review_holds_both_of_its_sections_and_their_subsections() {
    let document = parse_docx(&fixture()).unwrap();
    let text = found_text(&document, SectionKind::LiteratureReview);
    assert!(text.contains("Texto del marco conceptual."), "{text}");
    assert!(
        text.contains("Texto del concepto."),
        "a deeper heading stays inside: {text}"
    );
    assert!(text.contains("Texto del estado del arte."), "{text}");
}

#[test]
#[ignore = "WI-048 TASK-108: a step reads only the first section of its kind"]
fn the_problem_holds_the_introduction_and_the_problem_statement() {
    let document = parse_docx(&fixture()).unwrap();
    let text = found_text(&document, SectionKind::Problem);
    assert!(text.contains("Texto de la introducción."), "{text}");
    assert!(
        text.contains("Texto del planteamiento del problema."),
        "{text}"
    );
}

#[test]
#[ignore = "WI-048 TASK-107: the chapter heading must not swallow the text of its subsections"]
fn the_unknown_chapter_does_not_keep_the_text_of_the_literature_review() {
    let document = parse_docx(&fixture()).unwrap();
    let swallowed = document
        .sections
        .iter()
        .filter(|s| s.kind == SectionKind::Other)
        .any(|s| s.text.contains("Texto del estado del arte."));
    assert!(
        !swallowed,
        "the text of ESTADO DEL ARTE is inside an Other section"
    );
}
