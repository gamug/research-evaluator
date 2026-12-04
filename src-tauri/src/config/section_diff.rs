//! The difference between the text of one section in two revisions (FR-026). It works on
//! paragraphs: the longest common subsequence of the normalized paragraphs says which were kept,
//! and the rest are removed (only in the older) or added (only in the newer). Nothing leaves this
//! computer and no model is involved.
//!
//! The text comes from the chunks stored with each revision. A paragraph longer than a chunk was
//! split at sentence ends, so it is compared as several paragraphs, and an edit early in it can
//! move the later split points. The counts here are of paragraphs as stored, which can be more
//! than the paragraphs the author changed; they are a measure of how much moved, not an exact
//! edit count. Recording paragraph boundaries would remove that, at the cost of a schema change.

use std::collections::HashMap;

use serde::Serialize;

use crate::parser::fingerprint::normalize;

/// How many added and how many removed paragraphs are returned as text. The counts are complete.
pub const MAX_PARAGRAPHS_SHOWN: usize = 20;

/// The largest table the exact algorithm fills, in cells. Past it, paragraphs are matched without
/// regard to their order, which stays linear.
const MAX_CELLS: usize = 4_000_000;

/// What changed in one section between two revisions; every delta is `b - a`. Paragraphs are as
/// stored, so a very long paragraph counts as several (see the module notes).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SectionDiff {
    pub words_a: usize,
    pub words_b: usize,
    pub words_delta: i64,
    pub paragraphs_kept: usize,
    pub paragraphs_added: usize,
    pub paragraphs_removed: usize,
    /// The first added paragraphs, as written in the newer revision, at most
    /// [`MAX_PARAGRAPHS_SHOWN`].
    pub added: Vec<String>,
    /// The first removed paragraphs, as written in the older revision.
    pub removed: Vec<String>,
    /// True when the section was too long for the exact comparison and paragraphs were matched
    /// without regard to order. Counts are still right unless a paragraph was moved.
    pub approximate: bool,
}

impl SectionDiff {
    /// Whether no paragraph was added or removed.
    pub fn is_unchanged(&self) -> bool {
        self.paragraphs_added == 0 && self.paragraphs_removed == 0
    }
}

/// The paragraphs of a text: blocks separated by a blank line, trimmed, none empty.
fn paragraphs(text: &str) -> Vec<&str> {
    text.split("\n\n")
        .map(str::trim)
        .filter(|paragraph| !paragraph.is_empty())
        .collect()
}

/// Compares the text of a section in an older revision (`a`) and a newer one (`b`).
pub fn diff_text(a: &str, b: &str) -> SectionDiff {
    let (paragraphs_a, paragraphs_b) = (paragraphs(a), paragraphs(b));

    // Each distinct normalized paragraph becomes a number, so comparing is cheap.
    let mut ids: HashMap<String, u32> = HashMap::new();
    let mut number = |paragraph: &str| {
        let next = u32::try_from(ids.len()).unwrap_or(u32::MAX);
        *ids.entry(normalize(paragraph)).or_insert(next)
    };
    let seq_a: Vec<u32> = paragraphs_a.iter().map(|p| number(p)).collect();
    let seq_b: Vec<u32> = paragraphs_b.iter().map(|p| number(p)).collect();

    let (kept_a, kept_b, approximate) = match_paragraphs(&seq_a, &seq_b);

    let pick = |paragraphs: &[&str], kept: &[bool]| -> Vec<String> {
        paragraphs
            .iter()
            .zip(kept)
            .filter(|(_, kept)| !**kept)
            .map(|(paragraph, _)| (*paragraph).to_owned())
            .collect()
    };
    let removed = pick(&paragraphs_a, &kept_a);
    let added = pick(&paragraphs_b, &kept_b);
    let words_a = a.split_whitespace().count();
    let words_b = b.split_whitespace().count();
    SectionDiff {
        words_a,
        words_b,
        words_delta: i64::try_from(words_b).unwrap_or(i64::MAX)
            - i64::try_from(words_a).unwrap_or(i64::MAX),
        paragraphs_kept: kept_a.iter().filter(|kept| **kept).count(),
        paragraphs_added: added.len(),
        paragraphs_removed: removed.len(),
        added: added.into_iter().take(MAX_PARAGRAPHS_SHOWN).collect(),
        removed: removed.into_iter().take(MAX_PARAGRAPHS_SHOWN).collect(),
        approximate,
    }
}

/// Marks the paragraphs of each side that are kept (matched with one of the other side).
fn match_paragraphs(a: &[u32], b: &[u32]) -> (Vec<bool>, Vec<bool>, bool) {
    let mut kept_a = vec![false; a.len()];
    let mut kept_b = vec![false; b.len()];

    // What both revisions share at the start and at the end needs no search.
    let prefix = a.iter().zip(b).take_while(|(x, y)| x == y).count();
    let suffix = a[prefix..]
        .iter()
        .rev()
        .zip(b[prefix..].iter().rev())
        .take_while(|(x, y)| x == y)
        .count();
    for i in 0..prefix {
        kept_a[i] = true;
        kept_b[i] = true;
    }
    for i in 0..suffix {
        kept_a[a.len() - 1 - i] = true;
        kept_b[b.len() - 1 - i] = true;
    }
    let (start_a, end_a) = (prefix, a.len() - suffix);
    let (start_b, end_b) = (prefix, b.len() - suffix);
    let (middle_a, middle_b) = (&a[start_a..end_a], &b[start_b..end_b]);

    let mut approximate = false;
    if middle_a.is_empty() || middle_b.is_empty() {
        // One side has nothing left to match.
    } else if middle_a.len().saturating_mul(middle_b.len()) <= MAX_CELLS {
        lcs(
            middle_a,
            middle_b,
            &mut kept_a[start_a..end_a],
            &mut kept_b[start_b..end_b],
        );
    } else {
        approximate = true;
        multiset(
            middle_a,
            middle_b,
            &mut kept_a[start_a..end_a],
            &mut kept_b[start_b..end_b],
        );
    }
    (kept_a, kept_b, approximate)
}

/// The longest common subsequence, by the usual table, marking the paragraphs it keeps.
fn lcs(a: &[u32], b: &[u32], kept_a: &mut [bool], kept_b: &mut [bool]) {
    let width = b.len() + 1;
    let mut table = vec![0u32; (a.len() + 1) * width];
    for i in (0..a.len()).rev() {
        for j in (0..b.len()).rev() {
            table[i * width + j] = if a[i] == b[j] {
                table[(i + 1) * width + j + 1] + 1
            } else {
                table[(i + 1) * width + j].max(table[i * width + j + 1])
            };
        }
    }
    let (mut i, mut j) = (0, 0);
    while i < a.len() && j < b.len() {
        if a[i] == b[j] {
            kept_a[i] = true;
            kept_b[j] = true;
            i += 1;
            j += 1;
        } else if table[(i + 1) * width + j] >= table[i * width + j + 1] {
            i += 1;
        } else {
            j += 1;
        }
    }
}

/// Matches paragraphs one to one without regard to their order.
fn multiset(a: &[u32], b: &[u32], kept_a: &mut [bool], kept_b: &mut [bool]) {
    let mut available: HashMap<u32, usize> = HashMap::new();
    for id in b {
        *available.entry(*id).or_insert(0) += 1;
    }
    for (index, id) in a.iter().enumerate() {
        if let Some(left) = available.get_mut(id) {
            if *left > 0 {
                *left -= 1;
                kept_a[index] = true;
            }
        }
    }
    let mut available: HashMap<u32, usize> = HashMap::new();
    for id in a {
        *available.entry(*id).or_insert(0) += 1;
    }
    for (index, id) in b.iter().enumerate() {
        if let Some(left) = available.get_mut(id) {
            if *left > 0 {
                *left -= 1;
                kept_b[index] = true;
            }
        }
    }
}
