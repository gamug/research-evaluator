//! Rebuilding the sections of a document from heading lines somebody chose (FR-036).

use std::path::{Path, PathBuf};

use research_evaluator_lib::parser::fingerprint::fingerprint;
use research_evaluator_lib::parser::model::{Document, FileKind, SectionKind};
use research_evaluator_lib::parser::outline::{
    apply_outline, OutlineEntry, OutlineError, OutlineSource,
};
use research_evaluator_lib::parser::{parse_document, parse_for_outline};

/// A source whose lines are `lines`; `""` separates paragraphs.
fn source(lines: &[&str]) -> OutlineSource {
    let mut document = Document::new(FileKind::Pdf);
    document.paragraphs = vec!["kept as parsed".to_owned()];
    OutlineSource {
        document,
        lines: lines.iter().map(|line| (*line).to_owned()).collect(),
    }
}

fn entry(line: usize, kind: SectionKind, title: &str) -> OutlineEntry {
    OutlineEntry {
        line,
        kind,
        title: title.to_owned(),
    }
}

fn sections(document: &Document) -> Vec<(SectionKind, &str, &str)> {
    document
        .sections
        .iter()
        .map(|s| (s.kind, s.title.as_str(), s.text.as_str()))
        .collect()
}

#[test]
fn chosen_headings_become_sections_with_the_text_up_to_the_next_one() {
    let lines = [
        "A proposal",
        "",
        "Why it matters",
        "The first line",
        "goes on here.",
        "",
        "A second paragraph.",
        "How we will do it",
        "Interviews.",
    ];
    let document = apply_outline(
        source(&lines),
        &[
            entry(2, SectionKind::Problem, "Why it matters"),
            entry(7, SectionKind::Methodology, "How we will do it"),
        ],
    )
    .unwrap();

    assert_eq!(
        sections(&document),
        vec![
            (
                SectionKind::Problem,
                "Why it matters",
                "The first line goes on here.\nA second paragraph."
            ),
            (SectionKind::Methodology, "How we will do it", "Interviews."),
        ]
    );
    assert_eq!(document.preamble, vec!["A proposal".to_owned()]);
    assert_eq!(document.headings, 2);
    // What the whole-document fingerprint reads is the local parse's, untouched.
    assert_eq!(document.paragraphs, vec!["kept as parsed".to_owned()]);
}

#[test]
fn a_heading_of_another_kind_ends_the_section_before_it() {
    let document = apply_outline(
        source(&["Goals", "Measure.", "Scope", "Three campuses."]),
        &[
            entry(0, SectionKind::Objectives, "Goals"),
            entry(2, SectionKind::Other, "Scope"),
        ],
    )
    .unwrap();

    assert_eq!(
        sections(&document),
        vec![
            (SectionKind::Objectives, "Goals", "Measure."),
            (SectionKind::Other, "Scope", "Three campuses."),
        ]
    );
}

#[test]
fn the_reference_list_ends_a_section_even_when_it_was_not_chosen() {
    let document = apply_outline(
        source(&["Findings", "It worked.", "", "References", "Smith (2020)."]),
        &[entry(0, SectionKind::Results, "Findings")],
    )
    .unwrap();

    assert_eq!(
        sections(&document),
        vec![
            (SectionKind::Results, "Findings", "It worked."),
            (SectionKind::Other, "References", "Smith (2020)."),
        ]
    );
}

#[test]
fn a_reference_heading_before_the_first_chosen_heading_stays_in_the_preamble() {
    // A contents page can list the reference list before any section starts.
    let document = apply_outline(
        source(&["References", "", "Front matter.", "", "Goals", "Measure."]),
        &[entry(4, SectionKind::Objectives, "Goals")],
    )
    .unwrap();

    assert_eq!(
        sections(&document),
        vec![(SectionKind::Objectives, "Goals", "Measure.")]
    );
    assert_eq!(
        document.preamble,
        vec!["References".to_owned(), "Front matter.".to_owned()]
    );
}

#[test]
fn a_heading_with_nothing_after_it_gives_an_empty_section() {
    let document = apply_outline(
        source(&["Goals", "Findings"]),
        &[
            entry(0, SectionKind::Objectives, "Goals"),
            entry(1, SectionKind::Results, "Findings"),
        ],
    )
    .unwrap();

    assert_eq!(
        sections(&document),
        vec![
            (SectionKind::Objectives, "Goals", ""),
            (SectionKind::Results, "Findings", ""),
        ]
    );
}

#[test]
fn headings_given_out_of_order_or_twice_are_read_in_file_order_once() {
    let document = apply_outline(
        source(&["Goals", "Measure.", "Method", "Ask."]),
        &[
            entry(2, SectionKind::Methodology, "Method"),
            entry(0, SectionKind::Objectives, "Goals"),
            entry(2, SectionKind::Results, "Method"),
        ],
    )
    .unwrap();

    assert_eq!(
        sections(&document),
        vec![
            (SectionKind::Objectives, "Goals", "Measure."),
            (SectionKind::Methodology, "Method", "Ask."),
        ]
    );
}

#[test]
fn an_outline_with_no_heading_is_refused() {
    let refused = apply_outline(source(&["Goals"]), &[]);
    assert_eq!(refused, Err(OutlineError::Empty));
}

#[test]
fn an_outline_that_no_longer_matches_the_file_is_refused() {
    let lines = ["Goals", "", "Measure."];
    for wrong in [
        entry(0, SectionKind::Objectives, "Objectives"),
        entry(9, SectionKind::Objectives, "Goals"),
        entry(1, SectionKind::Objectives, ""),
    ] {
        let refused = apply_outline(source(&lines), std::slice::from_ref(&wrong));
        assert_eq!(refused, Err(OutlineError::Stale), "{wrong:?}");
    }
}

fn fixture(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("fixtures")
        .join(name)
}

/// Choosing the headings the local rules find gives the same sections and the same
/// whole-document fingerprint as the local parse, so duplicate refusal behaves as before.
#[test]
fn the_local_headings_of_a_file_chosen_as_an_outline_give_its_local_sections() {
    for name in ["thesis_en.pdf", "thesis_en.docx"] {
        let local = parse_document(&fixture(name)).unwrap();
        let source = parse_for_outline(&fixture(name)).unwrap();
        assert_eq!(source.document, local, "{name}");

        let mut from = 0;
        let entries: Vec<OutlineEntry> = local
            .sections
            .iter()
            .map(|section| {
                let line = from
                    + source.lines[from..]
                        .iter()
                        .position(|line| *line == section.title)
                        .unwrap_or_else(|| panic!("{name}: no line {:?}", section.title));
                from = line + 1;
                entry(line, section.kind, &section.title)
            })
            .collect();
        let outlined = apply_outline(source, &entries).unwrap();

        let shape = |document: &Document| -> Vec<(SectionKind, String)> {
            document
                .sections
                .iter()
                .map(|s| (s.kind, s.title.clone()))
                .collect()
        };
        assert_eq!(shape(&outlined), shape(&local), "{name}");
        assert_eq!(
            fingerprint(&outlined).whole,
            fingerprint(&local).whole,
            "{name}"
        );
        for (rebuilt, parsed) in outlined.sections.iter().zip(&local.sections) {
            let words = |text: &str| text.split_whitespace().collect::<Vec<_>>().join(" ");
            assert_eq!(
                words(&rebuilt.text),
                words(&parsed.text),
                "{name}: {}",
                parsed.title
            );
        }
    }
}
