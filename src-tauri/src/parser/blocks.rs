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
/// does. A deeper heading stays inside the current section as a line of its text.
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
    for block in blocks {
        match block {
            Block::Heading(level, title) if Some(level) <= section_level => {
                document.headings += 1;
                in_references = is_references_heading(&title);
                document.sections.push(Section {
                    kind: classify_heading(&title),
                    title,
                    text: String::new(),
                });
            }
            Block::Heading(_, title) => {
                document.headings += 1;
                if let Some(section) = document.sections.last_mut() {
                    push_line(&mut section.text, &title);
                }
            }
            Block::Paragraph(paragraph) => {
                if is_references_heading(&paragraph) {
                    // an unstyled "References" line still opens the reference list
                    in_references = true;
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
