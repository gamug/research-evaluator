//! The step both parsers share: turning a flat list of headings and paragraphs into the
//! document model.

use super::metrics::count_citations;
use super::model::{
    classify_heading, is_references_heading, Document, FileKind, Section, SectionKind,
};

/// A paragraph of the body, outside tables.
pub(super) enum Block {
    /// A heading with its level (1 is the highest) and text.
    Heading(u8, String),
    Paragraph(String),
}

/// Builds the sections, the paragraphs and the text metrics from the body blocks.
///
/// A heading starts a section when its level is at most the section level, which is the highest
/// (smallest) level among the headings that name a known section, or among all headings when none
/// does. A deeper heading stays inside the current section as a line of its text, except that a
/// heading of a known kind below a heading that is not a known kind (a chapter such as "Theoretical
/// Framework") also starts a section, so the chapter does not swallow it. No section is started
/// that way after the reference list: a "Methodology" in the annexes stays annex text.
pub(super) fn assemble(blocks: Vec<Block>, source: FileKind) -> Document {
    let headings = blocks.iter().filter_map(|block| match block {
        Block::Heading(level, title) => Some((*level, title.as_str())),
        Block::Paragraph(_) => None,
    });
    let known = headings
        .clone()
        .filter(|(_, title)| classify_heading(title) != SectionKind::Other)
        .map(|(level, _)| level)
        .min();
    let section_level = known.or_else(|| headings.map(|(level, _)| level).min());

    let mut document = Document::new(source);
    let mut in_references = false;
    // Set once the reference list has begun and never cleared: nothing after it is promoted.
    let mut references_seen = false;
    // The headings that started a section, as (level, is a known kind): the nearest one at a
    // shallower level is the section this heading sits under. A subheading that stayed inside a
    // section is text of it, not a section to sit under.
    let mut above: Vec<(u8, bool)> = Vec::new();
    for block in blocks {
        match block {
            Block::Heading(level, title) => {
                while above.last().is_some_and(|(top, _)| *top >= level) {
                    above.pop();
                }
                let known_kind = classify_heading(&title) != SectionKind::Other;
                let under_unknown = above.last().is_some_and(|(_, known)| !known);
                document.headings += 1;
                if Some(level) <= section_level || (known_kind && under_unknown && !references_seen)
                {
                    above.push((level, known_kind));
                    in_references = is_references_heading(&title);
                    references_seen |= in_references;
                    document.sections.push(Section {
                        kind: classify_heading(&title),
                        title,
                        text: String::new(),
                    });
                } else if let Some(section) = document.sections.last_mut() {
                    push_line(&mut section.text, &title);
                }
            }
            Block::Paragraph(paragraph) => {
                if is_references_heading(&paragraph) {
                    // an unstyled "References" line still opens the reference list
                    in_references = true;
                    references_seen = true;
                } else if in_references {
                    document.references += 1;
                } else {
                    document.citations += count_citations(&paragraph);
                }
                match document.sections.last_mut() {
                    Some(section) => push_line(&mut section.text, &paragraph),
                    None => document.preamble.push(paragraph.clone()),
                }
                document.paragraphs.push(paragraph);
            }
        }
    }
    document
}

fn push_line(text: &mut String, line: &str) {
    if !text.is_empty() {
        text.push('\n');
    }
    text.push_str(line);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn h(level: u8, title: &str) -> Block {
        Block::Heading(level, title.to_owned())
    }
    fn p(text: &str) -> Block {
        Block::Paragraph(text.to_owned())
    }
    fn kinds(document: &Document) -> Vec<(SectionKind, &str)> {
        document
            .sections
            .iter()
            .map(|s| (s.kind, s.title.as_str()))
            .collect()
    }

    #[test]
    fn a_known_heading_under_a_known_section_stays_inside_it() {
        let document = assemble(
            vec![
                h(1, "Introduction"),
                p("intro text"),
                h(1, "Literature Review"),
                h(2, "Methodology"),
                p("inside the review"),
                h(1, "Results"),
            ],
            FileKind::Docx,
        );
        assert_eq!(
            kinds(&document),
            vec![
                (SectionKind::Problem, "Introduction"),
                (SectionKind::LiteratureReview, "Literature Review"),
                (SectionKind::Results, "Results"),
            ]
        );
        assert!(document.sections[1].text.contains("inside the review"));
    }

    #[test]
    fn the_unknown_chapter_keeps_only_text_before_its_first_known_subsection() {
        let document = assemble(
            vec![
                h(1, "Introduction"),
                h(1, "The Field Site"),
                p("chapter opening"),
                h(2, "Literature Review"),
                p("review text"),
                h(3, "Prior work"),
                p("deeper text"),
                h(2, "Methodology"),
                p("method text"),
            ],
            FileKind::Docx,
        );
        assert_eq!(
            kinds(&document),
            vec![
                (SectionKind::Problem, "Introduction"),
                (SectionKind::Other, "The Field Site"),
                (SectionKind::LiteratureReview, "Literature Review"),
                (SectionKind::Methodology, "Methodology"),
            ]
        );
        assert_eq!(document.sections[1].text, "chapter opening");
        // a deeper unknown heading stays inside the section it opens under
        assert!(document.sections[2].text.contains("Prior work"));
        assert!(document.sections[2].text.contains("deeper text"));
    }

    #[test]
    fn a_known_looking_heading_after_the_references_is_not_a_section() {
        let document = assemble(
            vec![
                h(1, "Introduction"),
                h(1, "References"),
                p("Smith 2020"),
                h(1, "Annexes"),
                h(2, "Methodology"),
                p("annex text"),
            ],
            FileKind::Docx,
        );
        assert!(
            document
                .sections
                .iter()
                .all(|s| s.kind != SectionKind::Methodology),
            "{:?}",
            kinds(&document)
        );
        assert!(document
            .sections
            .last()
            .unwrap()
            .text
            .contains("annex text"));
    }

    #[test]
    fn a_known_heading_under_an_unknown_subheading_of_a_known_section_stays_inside_it() {
        let document = assemble(
            vec![
                h(1, "Literature Review"),
                h(2, "Prior Work"),
                h(3, "Methodology"),
                p("method of the review"),
                h(1, "Results"),
            ],
            FileKind::Docx,
        );
        assert_eq!(
            kinds(&document),
            vec![
                (SectionKind::LiteratureReview, "Literature Review"),
                (SectionKind::Results, "Results"),
            ]
        );
        assert!(document.sections[0].text.contains("method of the review"));
    }
}
