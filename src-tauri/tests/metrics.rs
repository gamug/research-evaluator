//! The metrics shown for a document are computed locally from the parsed model.

use std::path::{Path, PathBuf};

use research_evaluator_lib::parser::docx::parse_docx;
use research_evaluator_lib::parser::metrics::compute_metrics;
use research_evaluator_lib::parser::model::{Document, FileKind};
use research_evaluator_lib::parser::pdf::parse_pdf;

fn fixture(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("fixtures")
        .join(name)
}

#[test]
fn metrics_match_the_docx_fixture_counts() {
    let document = parse_docx(&fixture("thesis_en.docx")).unwrap();
    let metrics = compute_metrics(&document);
    assert_eq!(metrics.pages, Some(7));
    assert_eq!(metrics.tables, 1);
    assert_eq!(metrics.figures, 1);
    assert_eq!(metrics.citations, 3);
    assert_eq!(metrics.references, 3);
    assert_eq!(metrics.sections, document.sections.len());
    assert_eq!(metrics.paragraphs, document.paragraphs.len());
    let words: usize = document
        .paragraphs
        .iter()
        .map(|p| p.split_whitespace().count())
        .sum();
    assert_eq!(metrics.words, words);
    assert!(metrics.words > 0);
    assert!((metrics.avg_paragraph_words - words as f32 / metrics.paragraphs as f32).abs() < 1e-4);
    assert!(metrics.headings >= metrics.sections);
    assert!(!metrics.approximate);
}

#[test]
fn headings_include_those_deeper_than_a_section() {
    let document = parse_pdf(&fixture("subsections.pdf")).unwrap();
    let metrics = compute_metrics(&document);
    assert_eq!(metrics.sections, 2);
    assert_eq!(metrics.headings, 4);
}

#[test]
fn pdf_metrics_are_flagged_approximate() {
    let document = parse_pdf(&fixture("thesis_en.pdf")).unwrap();
    assert!(compute_metrics(&document).approximate);
}

#[test]
fn empty_document_has_zero_metrics_without_panicking() {
    let metrics = compute_metrics(&Document::new(FileKind::Docx));
    assert_eq!(metrics.words, 0);
    assert_eq!(metrics.paragraphs, 0);
    assert_eq!(metrics.sections, 0);
    assert_eq!(metrics.headings, 0);
    assert_eq!(metrics.pages, None);
    assert_eq!(metrics.avg_paragraph_words, 0.0);
    assert!(!metrics.avg_paragraph_words.is_nan());
}
