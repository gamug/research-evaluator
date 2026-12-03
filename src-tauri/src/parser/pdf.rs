//! Reads a PDF: the text is extracted locally, headings are found from text patterns (numbered
//! headings and known section titles) and the metrics are computed from the text. Nothing here
//! calls the language model. A PDF has no heading styles, so this is a heuristic (adr-012).

use std::collections::HashSet;
use std::fs::File;
use std::io::Read;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::Path;

use super::blocks::{assemble, Block};
use super::model::{classify_heading, is_references_heading, Document, FileKind, SectionKind};
use super::ParseError;

/// The largest file that is read, so a crafted file cannot exhaust memory.
const MAX_FILE_BYTES: u64 = 64 * 1024 * 1024;

/// A heading line is short.
const MAX_HEADING_WORDS: usize = 12;

/// Parses the PDF at `path` into the document model.
pub fn parse_pdf(path: &Path) -> Result<Document, ParseError> {
    let unreadable =
        |error: std::io::Error| ParseError::Unreadable(format!("{}: {error}", path.display()));
    let mut bytes = Vec::new();
    File::open(path)
        .map_err(unreadable)?
        .take(MAX_FILE_BYTES + 1)
        .read_to_end(&mut bytes)
        .map_err(unreadable)?;
    if bytes.len() as u64 > MAX_FILE_BYTES {
        return Err(ParseError::Malformed("the file is too large".to_owned()));
    }
    if !bytes.starts_with(b"%PDF-") {
        return Err(ParseError::NotAPdf);
    }

    // The extraction library can panic on a damaged file; that must not take the app down.
    let pages = catch_unwind(AssertUnwindSafe(|| {
        pdf_extract::extract_text_from_mem_by_pages(&bytes)
    }))
    .map_err(|_| ParseError::Malformed("the PDF could not be read".to_owned()))?
    .map_err(|error| ParseError::Malformed(format!("the PDF could not be read: {error}")))?;

    let text = pages.join("\n");
    let mut document = assemble(blocks(&text), FileKind::Pdf);
    document.pages = Some(pages.len());
    let (tables, figures) = count_captions(&text);
    document.tables = tables;
    document.figures = figures;
    Ok(document)
}

/// Groups the extracted lines into headings and paragraphs. A blank line ends a paragraph, a
/// heading ends one too, and inside the reference list a line that starts with `[1]` begins a
/// new entry, because extracted entries often run together.
fn blocks(text: &str) -> Vec<Block> {
    let mut blocks = Vec::new();
    let mut paragraph = String::new();
    let mut in_references = false;

    for raw in text.lines() {
        let line = raw.split_whitespace().collect::<Vec<_>>().join(" ");
        if line.is_empty() {
            flush(&mut paragraph, &mut blocks);
        } else if let Some(level) = heading_level(&line) {
            flush(&mut paragraph, &mut blocks);
            in_references = is_references_heading(&line);
            blocks.push(Block::Heading(level, line));
        } else {
            if in_references && starts_numbered_entry(&line) {
                flush(&mut paragraph, &mut blocks);
            }
            if !paragraph.is_empty() {
                paragraph.push(' ');
            }
            paragraph.push_str(&line);
        }
    }
    flush(&mut paragraph, &mut blocks);
    blocks
}

fn flush(paragraph: &mut String, blocks: &mut Vec<Block>) {
    if !paragraph.is_empty() {
        blocks.push(Block::Paragraph(std::mem::take(paragraph)));
    }
}

/// `[12] Smith...` starts a numbered reference entry.
fn starts_numbered_entry(line: &str) -> bool {
    line.strip_prefix('[')
        .and_then(|rest| rest.split_once(']'))
        .is_some_and(|(digits, _)| !digits.is_empty() && digits.chars().all(|c| c.is_ascii_digit()))
}

/// The heading level of a line, or `None` when it is not a heading. A numbered heading's level
/// is the number of parts in its number (`2.1` is level 2); a title without a number is level 1.
///
/// A line is a heading when it is short, does not end like a sentence, and either names a known
/// section or starts with a section number (`1.`, `2.1`, or a bare number before a known title).
fn heading_level(line: &str) -> Option<u8> {
    if line.split_whitespace().count() > MAX_HEADING_WORDS
        || line.ends_with(['.', ',', ';', ':', '?', '!'])
    {
        return None;
    }
    let known = classify_heading(line) != SectionKind::Other || is_references_heading(line);

    if let Some((number, title)) = line.split_once(' ') {
        let dotted = number.trim_end_matches('.');
        let parts: Vec<&str> = dotted.split('.').collect();
        let numeric = !parts.is_empty()
            && parts.iter().all(|part| {
                (1..=2).contains(&part.len()) && part.chars().all(|c| c.is_ascii_digit())
            });
        let starts_like_a_title = title.chars().next().is_some_and(char::is_uppercase);
        if numeric && starts_like_a_title {
            // `1. Introduction` and `2.1 Prior Work` are headings; a bare `3 Related Work` only
            // when it names a known section, so `5 Apples` stays text.
            let marked = number.ends_with('.') || parts.len() > 1;
            if marked || known {
                return Some(parts.len() as u8);
            }
        }
    }
    known.then_some(1)
}

/// Counts distinct table and figure captions such as `Table 1: ...` or `Figura 2.`
fn count_captions(text: &str) -> (usize, usize) {
    let mut tables = HashSet::new();
    let mut figures = HashSet::new();
    for line in text.lines() {
        let line = line.trim_start();
        let mut words = line.splitn(3, char::is_whitespace);
        let (Some(label), Some(number)) = (words.next(), words.next()) else {
            continue;
        };
        let digits: String = number.chars().take_while(char::is_ascii_digit).collect();
        let rest = &number[digits.len()..];
        let has_separator = rest.starts_with([':', '.', '-', '–'])
            || (rest.is_empty() && words.next().is_some_and(|w| w.starts_with(['-', '–', ':'])));
        if digits.is_empty() || !has_separator {
            continue;
        }
        match label.to_lowercase().as_str() {
            "table" | "tabla" => {
                tables.insert(digits);
            }
            "figure" | "fig." | "figura" => {
                figures.insert(digits);
            }
            _ => {}
        }
    }
    (tables.len(), figures.len())
}
