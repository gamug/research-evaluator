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
use super::outline::OutlineSource;
use super::ParseError;

/// The largest file that is read, so a crafted file cannot exhaust memory.
const MAX_FILE_BYTES: u64 = 64 * 1024 * 1024;

/// A heading line is short.
const MAX_HEADING_WORDS: usize = 12;

/// Parses the PDF at `path` into the document model.
pub fn parse_pdf(path: &Path) -> Result<Document, ParseError> {
    read_pdf(path).map(|source| source.document)
}

/// Like [`parse_pdf`], keeping the lines of the file.
pub(super) fn read_pdf(path: &Path) -> Result<OutlineSource, ParseError> {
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
    let lines = lines_of(&text);
    let mut document = assemble(blocks(&lines), FileKind::Pdf);
    document.pages = Some(pages.len());
    let (tables, figures) = count_captions(&text);
    document.tables = tables;
    document.figures = figures;
    Ok(OutlineSource { document, lines })
}

/// The extracted lines with their whitespace collapsed, without the lines that are only a page
/// number. A blank line stays, as `""`.
fn lines_of(text: &str) -> Vec<String> {
    text.lines()
        .map(|raw| raw.split_whitespace().collect::<Vec<_>>().join(" "))
        .filter(|line| !is_page_number(line))
        .collect()
}

/// Groups the extracted lines into headings and paragraphs. A blank line ends a paragraph, a
/// heading ends one too, and a line that is only a page number is dropped. Inside the reference
/// list a line that begins a new entry starts a new paragraph, because extracted entries often
/// run together when the lines are tightly spaced.
fn blocks(lines: &[String]) -> Vec<Block> {
    let mut blocks = Vec::new();
    let mut paragraph = String::new();
    let mut in_references = false;
    // The number of the last numbered heading, such as `[2, 1]` for `2.1`.
    let mut last_number: Vec<u32> = Vec::new();

    for (index, line) in lines.iter().enumerate() {
        if line.is_empty() {
            flush(&mut paragraph, &mut blocks);
            continue;
        }
        let next = lines[index + 1..].iter().find(|next| !next.is_empty());
        if let Some((level, number)) = heading(line, next.map(String::as_str), &last_number) {
            flush(&mut paragraph, &mut blocks);
            in_references = is_references_heading(line);
            if !number.is_empty() {
                last_number = number;
            }
            blocks.push(Block::Heading(level, line.clone()));
        } else {
            if in_references && starts_reference_entry(&paragraph, line) {
                flush(&mut paragraph, &mut blocks);
            }
            if !paragraph.is_empty() {
                paragraph.push(' ');
            }
            paragraph.push_str(line);
        }
    }
    flush(&mut paragraph, &mut blocks);
    blocks
}

/// Turns into headings the paragraphs that read as one by the rules for a PDF line, for a file
/// that marks no heading itself (adr-023). A numbered line with no known name counts only when the
/// known headings are numbered too: otherwise it is taken for an item of a typed list.
pub(super) fn mark_headings(blocks: &mut [Block]) {
    let numbered_headings = blocks.iter().any(|block| match block {
        Block::Paragraph(line) => {
            is_known_name(line)
                && section_number(line).is_some()
                && heading(line, None, &[]).is_some()
        }
        Block::Heading(..) => false,
    });
    let mut last_number: Vec<u32> = Vec::new();
    for index in 0..blocks.len() {
        let Block::Paragraph(line) = &blocks[index] else {
            continue;
        };
        let next = match blocks.get(index + 1) {
            Some(Block::Paragraph(next)) => Some(next.as_str()),
            _ => None,
        };
        if let Some((level, number)) = heading(line, next, &last_number) {
            if !numbered_headings && !is_known_name(line) {
                continue;
            }
            if !number.is_empty() {
                last_number = number;
            }
            blocks[index] = Block::Heading(level, line.clone());
        }
    }
}

fn flush(paragraph: &mut String, blocks: &mut Vec<Block>) {
    if !paragraph.is_empty() {
        blocks.push(Block::Paragraph(std::mem::take(paragraph)));
    }
}

/// A line of one to four digits is a page number (or a stray table cell), not text.
fn is_page_number(line: &str) -> bool {
    (1..=4).contains(&line.len()) && line.chars().all(|c| c.is_ascii_digit())
}

/// Whether `line` begins a new reference entry, given the entry collected so far: a `[12]` or
/// `12.` number, or a line that starts with a capital and has a year near its start, after an
/// entry that ended with a full stop (`Lee, K. (2018). Naps and recall.`).
fn starts_reference_entry(entry: &str, line: &str) -> bool {
    if entry.is_empty() {
        return false;
    }
    if let Some(rest) = line.strip_prefix('[') {
        if let Some((digits, _)) = rest.split_once(']') {
            if !digits.is_empty() && digits.chars().all(|c| c.is_ascii_digit()) {
                return true;
            }
        }
    }
    if let Some((number, rest)) = line.split_once(". ") {
        if (1..=3).contains(&number.len())
            && number.chars().all(|c| c.is_ascii_digit())
            && rest.chars().next().is_some_and(char::is_uppercase)
        {
            return true;
        }
    }
    entry.ends_with('.')
        && line.chars().next().is_some_and(char::is_uppercase)
        && has_year(&line.chars().take(60).collect::<String>())
}

/// Whether the text holds a four-digit year from 1900 to 2099.
fn has_year(text: &str) -> bool {
    text.as_bytes().windows(4).any(|window| {
        window.iter().all(u8::is_ascii_digit)
            && (window.starts_with(b"19") || window.starts_with(b"20"))
    })
}

/// Words a title does not end with, in English and Spanish: a line that ends with one is a
/// sentence cut at the end of a line.
const DANGLING_WORDS: &[&str] = &[
    "a", "an", "the", "of", "from", "to", "in", "on", "at", "by", "for", "with", "and", "or",
    "that", "which", "were", "was", "is", "are", "de", "del", "la", "las", "el", "los", "en",
    "con", "por", "para", "y", "o", "que", "se", "un", "una",
];

/// Whether the line names a known section or the reference list.
fn is_known_name(line: &str) -> bool {
    classify_heading(line) != SectionKind::Other || is_references_heading(line)
}

/// A heading's level and, when it starts with a section number, that number; `None` when the
/// line is not a heading. A numbered heading's level is the number of parts (`2.1` is level 2);
/// a title without a number is level 1.
///
/// A line is a heading when it is short, does not end like a sentence, and either names a known
/// section (adr-006), or starts with a section number and reads like a title: it is the next
/// number in sequence after the previous numbered heading, it does not end on a word like `from`,
/// and the next line does not continue it in lower case. That keeps `1. Introduction` and
/// `2.1 Prior Work` and rejects a numbered list item or a wrapped sentence. A bare number
/// (`3 Related Work`) counts only before a known title.
fn heading(line: &str, next: Option<&str>, last: &[u32]) -> Option<(u8, Vec<u32>)> {
    let words: Vec<&str> = line.split_whitespace().collect();
    if words.len() > MAX_HEADING_WORDS || line.ends_with(['.', ',', ';', ':', '?', '!']) {
        return None;
    }
    let known = is_known_name(line);
    let numbered = section_number(line);

    match numbered {
        Some((number, dotted, title)) => {
            if known {
                return Some((number.len() as u8, number));
            }
            let continues =
                next.is_some_and(|next| next.chars().next().is_some_and(char::is_lowercase));
            let dangling = words
                .last()
                .is_some_and(|word| DANGLING_WORDS.contains(&word.to_lowercase().as_str()));
            let title_like = title.chars().next().is_some_and(char::is_uppercase)
                && words.len() <= 9
                && !dangling
                && !continues;
            if dotted && title_like && is_next_number(last, &number) {
                return Some((number.len() as u8, number));
            }
            None
        }
        None => known.then(|| (1, Vec::new())),
    }
}

/// Splits `2.1 Prior Work` into its number `[2, 1]`, whether it is written with a dot (`1.` or
/// `2.1`) and the title.
fn section_number(line: &str) -> Option<(Vec<u32>, bool, &str)> {
    let (number, title) = line.split_once(' ')?;
    let trimmed = number.trim_end_matches('.');
    let parts: Option<Vec<u32>> = trimmed
        .split('.')
        .map(|part| {
            (1..=2)
                .contains(&part.len())
                .then(|| part.parse::<u32>().ok())
                .flatten()
        })
        .collect();
    let dotted = number.ends_with('.') || trimmed.contains('.');
    Some((parts?, dotted, title))
}

/// Whether `number` follows the previous numbered heading: `3` after `2` or `2.4`, `2.2` after
/// `2.1`, `2.1` right after `2`, and `1` when there has been none.
fn is_next_number(last: &[u32], number: &[u32]) -> bool {
    let Some((own, parent)) = number.split_last() else {
        return false;
    };
    if parent.is_empty() {
        return *own == last.first().map_or(1, |previous| previous + 1);
    }
    if !last.starts_with(parent) {
        return false;
    }
    let previous = last.get(parent.len()).copied().unwrap_or(0);
    *own == previous + 1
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_misspelled_heading_line_opens_its_section() {
        let text = "Objetivos\n\nMedir el efecto.\n\nMetolodologia\n\nSe harán entrevistas.";
        let document = assemble(blocks(&lines_of(text)), FileKind::Pdf);
        let kinds: Vec<SectionKind> = document.sections.iter().map(|s| s.kind).collect();
        assert_eq!(kinds, [SectionKind::Objectives, SectionKind::Methodology]);
        assert_eq!(document.sections[0].text, "Medir el efecto.");
    }

    #[test]
    fn a_heading_the_rules_miss_is_still_a_line_of_its_own() {
        let text = "Objetivos\nMedir el efecto.\nComo lo haremos\nCon entrevistas.";
        let lines = lines_of(text);
        assert!(lines.iter().any(|line| line == "Como lo haremos"));
        // The local parse reads it as part of the text around it.
        let document = assemble(blocks(&lines), FileKind::Pdf);
        assert_eq!(document.sections.len(), 1);
        assert!(document.sections[0].text.contains("Como lo haremos Con"));
    }
}
