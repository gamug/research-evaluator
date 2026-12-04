//! Splitting a document into chunks for the revision index (FR-028, adr-017).

use research_evaluator_lib::parser::chunk::{chunk, TARGET_CHARS};
use research_evaluator_lib::parser::model::{Document, FileKind, Section, SectionKind};

fn section(kind: SectionKind, title: &str, paragraphs: &[String]) -> Section {
    Section {
        kind,
        title: title.to_owned(),
        text: paragraphs.join("\n"),
    }
}

fn paragraphs(prefix: &str, count: usize, length: usize) -> Vec<String> {
    (0..count)
        .map(|n| {
            let mut text = format!("{prefix} paragraph {n}: ");
            while text.len() < length {
                text.push_str("word ");
            }
            text.trim_end().to_owned() + "."
        })
        .collect()
}

fn normalized(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn document(sections: Vec<Section>) -> Document {
    let mut document = Document::new(FileKind::Docx);
    document.sections = sections;
    document
}

#[test]
fn chunks_never_cross_a_section() {
    let doc = document(vec![
        section(
            SectionKind::Problem,
            "Problem",
            &paragraphs("alpha", 3, 100),
        ),
        section(
            SectionKind::Methodology,
            "Method",
            &paragraphs("beta", 3, 100),
        ),
    ]);
    let chunks = chunk(&doc);
    assert!(chunks.len() >= 2);
    for c in &chunks {
        match c.section.as_str() {
            "problem" => assert!(!c.text.contains("beta"), "{}", c.text),
            "methodology" => assert!(!c.text.contains("alpha"), "{}", c.text),
            other => panic!("unexpected section {other}"),
        }
    }
    // The ordinals run through the whole document, in order.
    let ordinals: Vec<usize> = chunks.iter().map(|c| c.ordinal).collect();
    assert_eq!(ordinals, (0..chunks.len()).collect::<Vec<_>>());
    assert_eq!(chunks[0].section, "problem");
    assert_eq!(chunks.last().unwrap().section, "methodology");
}

#[test]
fn joining_the_chunks_gives_the_section_text() {
    let body = paragraphs("alpha", 30, 200);
    let doc = document(vec![section(SectionKind::Problem, "Problem", &body)]);
    let chunks = chunk(&doc);
    assert!(
        chunks.len() > 1,
        "30 paragraphs of 200 characters need several chunks"
    );
    assert!(chunks
        .iter()
        .all(|c| c.text.chars().count() <= TARGET_CHARS));
    let joined = chunks
        .iter()
        .map(|c| c.text.as_str())
        .collect::<Vec<_>>()
        .join("\n\n");
    assert_eq!(normalized(&joined), normalized(&body.join("\n")));
}

#[test]
fn a_long_paragraph_is_split_at_sentence_ends() {
    let sentences: Vec<String> = (0..40)
        .map(|n| format!("Sentence number {n} says something about the study."))
        .collect();
    let paragraph = sentences.join(" ");
    assert!(paragraph.chars().count() > TARGET_CHARS * 2);
    let doc = document(vec![section(
        SectionKind::Results,
        "Results",
        std::slice::from_ref(&paragraph),
    )]);
    let chunks = chunk(&doc);
    assert!(chunks.len() >= 3);
    for c in &chunks {
        assert!(c.text.chars().count() <= TARGET_CHARS);
        assert!(c.text.ends_with('.'), "chunk ends mid-sentence: {}", c.text);
        assert!(c.text.starts_with("Sentence"));
    }
    let joined = chunks
        .iter()
        .map(|c| c.text.as_str())
        .collect::<Vec<_>>()
        .join(" ");
    assert_eq!(normalized(&joined), normalized(&paragraph));
}

#[test]
fn a_long_run_without_sentence_ends_is_split_at_spaces() {
    let paragraph = vec!["lorem"; 600].join(" ");
    let doc = document(vec![section(
        SectionKind::Results,
        "Results",
        std::slice::from_ref(&paragraph),
    )]);
    let chunks = chunk(&doc);
    assert!(chunks.len() >= 3);
    for c in &chunks {
        assert!(c.text.chars().count() <= TARGET_CHARS);
        assert!(
            c.text.split_whitespace().all(|w| w == "lorem"),
            "cut inside a word"
        );
    }
}

#[test]
fn a_document_with_no_text_gives_no_chunks() {
    assert!(chunk(&Document::new(FileKind::Pdf)).is_empty());
    let doc = document(vec![section(SectionKind::Problem, "Problem", &[])]);
    assert!(chunk(&doc).is_empty());
    let blank = document(vec![section(
        SectionKind::Problem,
        "Problem",
        &["   ".to_owned()],
    )]);
    assert!(chunk(&blank).is_empty());
}

#[test]
fn the_same_document_gives_the_same_chunks() {
    let doc = document(vec![
        section(
            SectionKind::Problem,
            "Problem",
            &paragraphs("alpha", 12, 300),
        ),
        section(
            SectionKind::Results,
            "Results",
            &paragraphs("beta", 12, 300),
        ),
    ]);
    assert_eq!(chunk(&doc), chunk(&doc.clone()));
}

#[test]
fn text_before_the_first_heading_is_kept_as_preamble() {
    let mut doc = document(vec![section(
        SectionKind::Problem,
        "Problem",
        &paragraphs("alpha", 1, 50),
    )]);
    doc.preamble = vec!["An abstract before any heading.".to_owned()];
    let chunks = chunk(&doc);
    assert_eq!(chunks[0].section, "preamble");
    assert_eq!(chunks[0].text, "An abstract before any heading.");
    assert_eq!(chunks[1].section, "problem");
    // A document with no headings at all is all preamble, so it can still be searched.
    let mut flat = Document::new(FileKind::Pdf);
    flat.preamble = vec!["Only text.".to_owned()];
    assert_eq!(chunk(&flat)[0].section, "preamble");
}

#[test]
fn every_section_of_a_kind_carries_its_key() {
    let doc = document(vec![
        section(SectionKind::Problem, "Problem", &paragraphs("first", 1, 50)),
        section(
            SectionKind::Problem,
            "Problem again",
            &paragraphs("second", 1, 50),
        ),
        section(SectionKind::Other, "Appendix", &paragraphs("third", 1, 50)),
    ]);
    let chunks = chunk(&doc);
    let labels: Vec<&str> = chunks.iter().map(|c| c.section.as_str()).collect();
    // Every section of a kind carries its key, so the stored text of the kind is what the
    // fingerprint and the evaluation read; `Other` is still `other`.
    assert_eq!(labels, ["problem", "problem", "other"]);
}
