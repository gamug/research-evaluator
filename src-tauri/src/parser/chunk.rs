//! Splits a document into the chunks kept with a revision (FR-028, adr-017). A chunk is made of
//! whole paragraphs, never crosses a section and does not overlap its neighbours, so the chunks of
//! a section joined with a blank line give back its text (up to whitespace). A paragraph longer
//! than the target is cut at sentence ends, and a sentence longer than the target at a space.
//! Nothing here calls the language model or the embedder.

use super::fingerprint::section_key;
use super::model::Document;

/// The most characters a chunk holds. About 900 keeps one chunk to a short passage, which is
/// what retrieval needs, and well inside the input size of a small embedding model.
pub const TARGET_CHARS: usize = 900;

/// Joins the paragraphs inside one chunk, and the chunks of a section when it is read back.
const PARAGRAPH_BREAK: &str = "\n\n";

/// The label of text before the first heading.
pub const PREAMBLE: &str = "preamble";

/// The label of a section that has no key: `Other`, and a second section of a kind already seen.
pub const OTHER: &str = "other";

/// One chunk. `ordinal` counts the chunks of the whole document from 0, in reading order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Chunk {
    pub section: String,
    pub ordinal: usize,
    pub text: String,
}

/// Chunks `document`: the text before the first heading as `preamble`, then each section in
/// order. The first section of a kind carries its key (`problem`, ...), as in the fingerprint;
/// `Other` sections and later sections of a kind already seen are `other`.
pub fn chunk(document: &Document) -> Vec<Chunk> {
    let mut parts: Vec<(String, Vec<String>)> = Vec::new();
    parts.push((PREAMBLE.to_owned(), document.preamble.clone()));
    let mut seen = Vec::new();
    for section in &document.sections {
        let label = match section_key(section.kind) {
            Some(key) if !seen.contains(&key) => {
                seen.push(key);
                key
            }
            _ => OTHER,
        };
        let lines = section.text.lines().map(str::to_owned).collect();
        parts.push((label.to_owned(), lines));
    }

    let mut chunks = Vec::new();
    for (label, paragraphs) in parts {
        for text in pack(&paragraphs) {
            let ordinal = chunks.len();
            chunks.push(Chunk {
                section: label.clone(),
                ordinal,
                text,
            });
        }
    }
    chunks
}

/// Packs paragraphs into texts of at most [`TARGET_CHARS`], keeping paragraphs whole when they
/// fit. Blank paragraphs are dropped.
fn pack(paragraphs: &[String]) -> Vec<String> {
    let mut packed = Vec::new();
    let mut current = String::new();
    let mut current_chars = 0;
    for paragraph in paragraphs {
        let paragraph = paragraph.trim();
        if paragraph.is_empty() {
            continue;
        }
        for piece in pieces(paragraph) {
            let chars = piece.chars().count();
            let added = if current.is_empty() {
                chars
            } else {
                current_chars + PARAGRAPH_BREAK.len() + chars
            };
            if !current.is_empty() && added > TARGET_CHARS {
                packed.push(std::mem::take(&mut current));
                current_chars = 0;
            }
            if current.is_empty() {
                current_chars = chars;
            } else {
                current.push_str(PARAGRAPH_BREAK);
                current_chars += PARAGRAPH_BREAK.len() + chars;
            }
            current.push_str(&piece);
        }
    }
    if !current.is_empty() {
        packed.push(current);
    }
    packed
}

/// One paragraph as texts that each fit in [`TARGET_CHARS`]: the paragraph itself when it fits,
/// otherwise groups of whole sentences, and a sentence that does not fit alone is cut at a space.
fn pieces(paragraph: &str) -> Vec<String> {
    if paragraph.chars().count() <= TARGET_CHARS {
        return vec![paragraph.to_owned()];
    }
    let mut pieces = Vec::new();
    let mut current = String::new();
    for sentence in sentences(paragraph) {
        for part in cut_at_spaces(sentence) {
            let joined = current.chars().count() + 1 + part.chars().count();
            if !current.is_empty() && joined > TARGET_CHARS {
                pieces.push(std::mem::take(&mut current));
            }
            if !current.is_empty() {
                current.push(' ');
            }
            current.push_str(&part);
        }
    }
    if !current.is_empty() {
        pieces.push(current);
    }
    pieces
}

/// The sentences of a paragraph: each ends at `.`, `!` or `?` followed by whitespace.
fn sentences(paragraph: &str) -> Vec<&str> {
    let mut sentences = Vec::new();
    let mut start = 0;
    let mut chars = paragraph.char_indices().peekable();
    while let Some((_, c)) = chars.next() {
        if matches!(c, '.' | '!' | '?') {
            if let Some(&(next, n)) = chars.peek() {
                if n.is_whitespace() {
                    sentences.push(paragraph[start..next].trim());
                    start = next;
                }
            }
        }
    }
    let rest = paragraph[start..].trim();
    if !rest.is_empty() {
        sentences.push(rest);
    }
    sentences.retain(|sentence| !sentence.is_empty());
    sentences
}

/// A sentence as parts of at most [`TARGET_CHARS`], cut at spaces. A word longer than the target
/// is cut at the target, because nothing better exists.
fn cut_at_spaces(sentence: &str) -> Vec<String> {
    if sentence.chars().count() <= TARGET_CHARS {
        return vec![sentence.to_owned()];
    }
    let mut parts = Vec::new();
    let mut current = String::new();
    for word in sentence.split_whitespace() {
        let mut word = word;
        while word.chars().count() > TARGET_CHARS {
            if !current.is_empty() {
                parts.push(std::mem::take(&mut current));
            }
            let cut = word
                .char_indices()
                .nth(TARGET_CHARS)
                .map_or(word.len(), |(index, _)| index);
            parts.push(word[..cut].to_owned());
            word = &word[cut..];
        }
        let joined = current.chars().count() + 1 + word.chars().count();
        if !current.is_empty() && joined > TARGET_CHARS {
            parts.push(std::mem::take(&mut current));
        }
        if !current.is_empty() {
            current.push(' ');
        }
        current.push_str(word);
    }
    if !current.is_empty() {
        parts.push(current);
    }
    parts
}
