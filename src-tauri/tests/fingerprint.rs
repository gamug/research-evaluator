//! Content and section fingerprints (FR-021).

use research_evaluator_lib::parser::fingerprint::{fingerprint, section_key};
use research_evaluator_lib::parser::model::{Document, FileKind, Section, SectionKind};

fn document(source: FileKind, problem: &str, methodology: &str) -> Document {
    let mut doc = Document::new(source);
    doc.paragraphs = vec![problem.to_owned(), methodology.to_owned()];
    doc.sections = vec![
        Section {
            kind: SectionKind::Problem,
            title: "Problem".to_owned(),
            text: problem.to_owned(),
        },
        Section {
            kind: SectionKind::Methodology,
            title: "Methodology".to_owned(),
            text: methodology.to_owned(),
        },
        Section {
            kind: SectionKind::Other,
            title: "Appendix".to_owned(),
            text: "extra".to_owned(),
        },
    ];
    doc
}

#[test]
fn same_text_in_pdf_and_docx_has_the_same_whole_hash() {
    let pdf = document(FileKind::Pdf, "We study X.", "We ran Y.");
    let mut docx = document(FileKind::Docx, "We study X.", "We ran Y.");
    // A parser may split the same words into different paragraphs.
    docx.paragraphs = vec!["We study X. We".to_owned(), "ran Y.".to_owned()];
    assert_eq!(fingerprint(&pdf).whole, fingerprint(&docx).whole);
    assert_eq!(fingerprint(&pdf).sections, fingerprint(&docx).sections);
}

#[test]
fn whitespace_and_case_changes_do_not_change_the_hash() {
    let a = document(FileKind::Pdf, "We study X.", "We ran Y.");
    let b = document(FileKind::Pdf, "  we   STUDY\nx. ", "we ran\ty.");
    assert_eq!(fingerprint(&a), fingerprint(&b));
}

#[test]
fn one_changed_word_changes_the_hash_and_only_its_section() {
    let a = fingerprint(&document(FileKind::Pdf, "We study X.", "We ran Y."));
    let b = fingerprint(&document(FileKind::Pdf, "We study X.", "We ran Z."));
    assert_ne!(a.whole, b.whole);
    assert_eq!(a.sections["problem"], b.sections["problem"]);
    assert_ne!(a.sections["methodology"], b.sections["methodology"]);
}

#[test]
fn no_text_is_returned_only_hashes() {
    let secret = "The patient cohort was recruited in Quito";
    let print = fingerprint(&document(FileKind::Pdf, secret, "We ran Y."));
    let json = serde_json::to_string(&print).unwrap();
    assert!(!json.to_lowercase().contains("quito"));
    let is_hash = |s: &str| s.len() == 64 && s.chars().all(|c| c.is_ascii_hexdigit());
    assert!(is_hash(&print.whole));
    assert!(print.sections.values().all(|h| is_hash(h)));
    // Only the evaluated kinds have a key; `Other` is not fingerprinted.
    assert_eq!(print.sections.len(), 2);
    assert_eq!(section_key(SectionKind::Other), None);
}

#[test]
fn the_fingerprint_of_a_joined_section_changes_when_either_part_changes() {
    let with_second = |second: &str| {
        let mut doc = document(FileKind::Pdf, "first", "m");
        doc.sections.push(Section {
            kind: SectionKind::Problem,
            title: "Problem again".to_owned(),
            text: second.to_owned(),
        });
        doc
    };
    let once = document(FileKind::Pdf, "first", "m");
    let joined = fingerprint(&with_second("second"));
    // The second part counts: it is no longer ignored.
    assert_ne!(
        joined.sections["problem"],
        fingerprint(&once).sections["problem"]
    );
    assert_ne!(
        joined.sections["problem"],
        fingerprint(&with_second("second, edited")).sections["problem"]
    );
    // The first part counts too.
    let mut edited = with_second("second");
    edited.sections[0].text = "first, edited".to_owned();
    assert_ne!(
        joined.sections["problem"],
        fingerprint(&edited).sections["problem"]
    );
    // The other sections are not touched.
    assert_eq!(
        joined.sections["methodology"],
        fingerprint(&once).sections["methodology"]
    );
}
