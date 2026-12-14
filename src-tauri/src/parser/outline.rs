//! Rebuilds the sections of a document from heading lines somebody chose (FR-036), for a file
//! whose headings the local rules do not know. Nothing here calls the model.

use std::collections::BTreeMap;
use std::fmt;

use super::model::{is_references_heading, Document, Section, SectionKind};

/// A file read for an outline: the local parse and the lines headings are chosen from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OutlineSource {
    pub document: Document,
    /// The lines of the file in order, whitespace collapsed; `""` separates paragraphs.
    pub lines: Vec<String>,
}

/// One chosen heading.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct OutlineEntry {
    /// The index of the heading in [`OutlineSource::lines`].
    pub line: usize,
    pub kind: SectionKind,
    /// The line as it read when it was chosen, so a file changed since is noticed.
    pub title: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OutlineError {
    /// No heading was chosen.
    Empty,
    /// A chosen heading is not at its line any more.
    Stale,
}

impl fmt::Display for OutlineError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Empty => write!(f, "No section heading was chosen."),
            Self::Stale => write!(
                f,
                "The file no longer matches the sections you reviewed. Review them again."
            ),
        }
    }
}

impl std::error::Error for OutlineError {}

/// Replaces the sections, the preamble and the heading count of the local parse with those of the
/// chosen headings. A section runs to the next heading; after the first of them, the heading of
/// the reference list ends one too, chosen or not. The body paragraphs stay as parsed, so the whole-document
/// fingerprint (and with it duplicate refusal) does not depend on the outline.
pub fn apply_outline(
    source: OutlineSource,
    entries: &[OutlineEntry],
) -> Result<Document, OutlineError> {
    let OutlineSource {
        mut document,
        lines,
    } = source;
    if entries.is_empty() {
        return Err(OutlineError::Empty);
    }

    for entry in entries {
        let line = lines.get(entry.line).filter(|line| !line.is_empty());
        if line != Some(&entry.title) {
            return Err(OutlineError::Stale);
        }
    }

    let starts: Vec<(usize, SectionKind)> = section_starts(&lines, entries).into_iter().collect();
    let ends = starts
        .iter()
        .skip(1)
        .map(|(line, _)| *line)
        .chain(std::iter::once(lines.len()));
    document.preamble = paragraphs(&lines[..starts[0].0]);
    document.sections = starts
        .iter()
        .zip(ends)
        .map(|(&(start, kind), end)| Section {
            kind,
            title: lines[start].clone(),
            text: paragraphs(&lines[start + 1..end]).join("\n"),
        })
        .collect();
    document.headings = document.sections.len();
    Ok(document)
}

/// The lines that open a section, in file order: the chosen ones and, after the first of them,
/// every heading of the reference list. The sections of an applied outline are in this order.
pub fn section_starts(lines: &[String], entries: &[OutlineEntry]) -> BTreeMap<usize, SectionKind> {
    let mut headings: BTreeMap<usize, SectionKind> = BTreeMap::new();
    for entry in entries {
        headings.entry(entry.line).or_insert(entry.kind);
    }
    // Before the first chosen heading there is no section to end.
    let first = headings.keys().next().copied().unwrap_or_default();
    for (index, line) in lines.iter().enumerate().skip(first) {
        if is_references_heading(line) {
            headings.entry(index).or_insert(SectionKind::Other);
        }
    }
    headings
}

/// The paragraphs of a run of lines: wrapped lines joined with a space, split at `""`.
fn paragraphs(lines: &[String]) -> Vec<String> {
    lines
        .split(|line| line.is_empty())
        .filter(|part| !part.is_empty())
        .map(|part| part.join(" "))
        .collect()
}
