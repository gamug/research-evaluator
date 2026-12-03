//! Local metrics computed from text. Nothing here calls the language model.

use super::model::{Document, FileKind};

/// Counts citations in `text`: numeric brackets such as `[1]`, `[2, 3]` and `[4-6]`, and
/// parenthetical author-year citations such as `(Smith, 2020)`, counting each `;`-separated
/// citation in a parenthesis. The rules are deliberately conservative: a bare year in
/// parentheses, a bracket without digits and an unbalanced bracket are not citations.
pub fn count_citations(text: &str) -> usize {
    let mut count = 0;
    let mut rest = text;
    while let Some(open) = rest.find(['[', '(']) {
        let opener = rest.as_bytes()[open];
        let closer = if opener == b'[' { ']' } else { ')' };
        let after = &rest[open + 1..];
        let Some(close) = after.find([closer, '[', '(']) else {
            break;
        };
        // A new opener before the closer means the first one was never closed: skip it.
        if !after[close..].starts_with(closer) {
            rest = after;
            continue;
        }
        let inside = &after[..close];
        count += if opener == b'[' {
            usize::from(is_numeric_citation(inside))
        } else {
            inside
                .split(';')
                .filter(|part| is_author_year(part))
                .count()
        };
        rest = &after[close + closer.len_utf8()..];
    }
    count
}

/// Digits separated by commas, semicolons, spaces, hyphens or dashes, with at least one digit.
fn is_numeric_citation(inside: &str) -> bool {
    inside.chars().any(|c| c.is_ascii_digit())
        && inside.chars().all(|c| {
            c.is_ascii_digit() || matches!(c, ',' | ';' | ' ' | '-' | '\u{2013}' | '\u{2014}')
        })
}

/// Text with a letter (the author) and a year.
fn is_author_year(part: &str) -> bool {
    part.chars().any(char::is_alphabetic) && has_year(part)
}

/// A standalone token of four digits from 1900 to 2030, optionally followed by one letter as in
/// `2020a`.
fn has_year(text: &str) -> bool {
    text.split(|c: char| !c.is_ascii_alphanumeric())
        .any(|token| {
            let digits = token
                .strip_suffix(|c: char| c.is_ascii_lowercase())
                .unwrap_or(token);
            digits.len() == 4
                && digits.chars().all(|c| c.is_ascii_digit())
                && digits
                    .parse::<u32>()
                    .is_ok_and(|year| (1900..=2030).contains(&year))
        })
}

/// The numbers shown for a document, all computed locally from the parsed model.
#[derive(Debug, Clone, PartialEq, serde::Serialize)]
pub struct Metrics {
    /// `None` when the file does not say (a DOCX without `app.xml`).
    pub pages: Option<usize>,
    pub sections: usize,
    pub words: usize,
    pub paragraphs: usize,
    pub tables: usize,
    pub figures: usize,
    pub citations: usize,
    pub references: usize,
    pub avg_paragraph_words: f32,
    pub headings: usize,
    /// True for a PDF: its sections, tables and figures come from text patterns, not structure.
    pub approximate: bool,
}

/// Computes the metrics of `doc`. Words are whitespace-separated tokens in the body paragraphs,
/// which include the reference list and exclude table cells. An empty document gives zeros.
pub fn compute_metrics(doc: &Document) -> Metrics {
    let words: usize = doc
        .paragraphs
        .iter()
        .map(|paragraph| paragraph.split_whitespace().count())
        .sum();
    let paragraphs = doc.paragraphs.len();
    Metrics {
        pages: doc.pages,
        sections: doc.sections.len(),
        words,
        paragraphs,
        tables: doc.tables,
        figures: doc.figures,
        citations: doc.citations,
        references: doc.references,
        avg_paragraph_words: if paragraphs == 0 {
            0.0
        } else {
            words as f32 / paragraphs as f32
        },
        headings: doc.headings,
        approximate: doc.source == FileKind::Pdf,
    }
}
