//! Matching the findings of a step between two revisions (FR-026). A finding is one
//! recommendation of the step's stored result. Two findings are the same one when the words they
//! use overlap enough, so a finding reworded between revisions is still recognised. It runs on
//! this computer and needs no model.
//!
//! What this can and cannot tell. It sees which words two findings share, not what they mean: two
//! findings about the same topic match even when they give opposite advice ("add" or "remove" a
//! limitations paragraph), and two that say the same thing in different words may not. So the
//! `remaining` group means "the same topic was raised again", and a view should say that.

use std::collections::BTreeSet;

use serde::Serialize;

/// The overlap (Dice coefficient of the sets of significant words) at or above which two findings
/// are taken as the same one. Fixed, so the same two evaluations always give the same answer.
pub const MATCH_THRESHOLD: f64 = 0.5;
const _: () = assert!(MATCH_THRESHOLD > 0.0 && MATCH_THRESHOLD < 1.0);

/// Words too common to say what a finding is about, in English and Spanish. Words shorter than
/// three letters are dropped as well.
const STOPWORDS: [&str; 24] = [
    "the", "and", "for", "with", "that", "this", "are", "was", "were", "not", "your", "from",
    "into", "los", "las", "del", "por", "con", "una", "para", "que", "como", "sus", "mas",
];

/// A finding that is in both revisions, as each revision words it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct RemainingFinding {
    pub a: String,
    pub b: String,
}

/// How the findings of one step changed from revision `a` to revision `b`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct FindingChanges {
    /// Only in the older revision: dealt with, or at least no longer raised.
    pub resolved: Vec<String>,
    /// Only in the newer revision.
    pub new: Vec<String>,
    /// In both.
    pub remaining: Vec<RemainingFinding>,
}

impl FindingChanges {
    pub fn is_empty(&self) -> bool {
        self.resolved.is_empty() && self.new.is_empty() && self.remaining.is_empty()
    }
}

/// How many letters of a word are compared. A crude stem that needs no dictionary and works in
/// both languages: plurals and verb forms keep the same start.
const STEM_LETTERS: usize = 5;

/// The significant words of a finding, each cut to its first [`STEM_LETTERS`] letters.
fn words(text: &str) -> BTreeSet<String> {
    text.split(|c: char| !c.is_alphanumeric())
        .map(str::to_lowercase)
        .filter(|word| word.chars().count() >= 3 && !STOPWORDS.contains(&word.as_str()))
        .map(|word| word.chars().take(STEM_LETTERS).collect())
        .collect()
}

/// The Dice coefficient of two word sets: twice the shared words over all the words counted on
/// each side. 1 is the same words, 0 is nothing in common.
fn overlap(a: &BTreeSet<String>, b: &BTreeSet<String>) -> f64 {
    if a.is_empty() || b.is_empty() {
        return 0.0;
    }
    let shared = a.intersection(b).count();
    2.0 * shared as f64 / (a.len() + b.len()) as f64
}

/// Matches the findings of the older revision (`a`) with those of the newer one (`b`), one to
/// one, the closest pairs first. Blank findings are ignored.
pub fn match_findings(a: &[String], b: &[String]) -> FindingChanges {
    let older: Vec<&String> = a.iter().filter(|f| !f.trim().is_empty()).collect();
    let newer: Vec<&String> = b.iter().filter(|f| !f.trim().is_empty()).collect();
    let words_a: Vec<_> = older.iter().map(|f| words(f)).collect();
    let words_b: Vec<_> = newer.iter().map(|f| words(f)).collect();

    // Each pair at or above the threshold is worth more than any gain in closeness, so the pairing
    // with the most matches wins and, among those, the closest overall.
    let mut worth = vec![vec![0.0; newer.len()]; older.len()];
    for (i, wa) in words_a.iter().enumerate() {
        for (j, wb) in words_b.iter().enumerate() {
            let score = if wa.is_empty() && wb.is_empty() {
                // Nothing significant to compare: only the same text is the same finding.
                f64::from(u8::from(
                    older[i].trim().to_lowercase() == newer[j].trim().to_lowercase(),
                ))
            } else {
                overlap(wa, wb)
            };
            if score >= MATCH_THRESHOLD {
                worth[i][j] = 1.0 + score;
            }
        }
    }
    let matched_a = best_assignment(&worth, newer.len());
    let mut taken_b = vec![false; newer.len()];
    for j in matched_a.iter().flatten() {
        taken_b[*j] = true;
    }

    let mut changes = FindingChanges::default();
    for (i, finding) in older.iter().enumerate() {
        match matched_a[i] {
            Some(j) => changes.remaining.push(RemainingFinding {
                a: (*finding).clone(),
                b: newer[j].clone(),
            }),
            None => changes.resolved.push((*finding).clone()),
        }
    }
    for (j, finding) in newer.iter().enumerate() {
        if !taken_b[j] {
            changes.new.push((*finding).clone());
        }
    }
    changes
}

/// The assignment of rows to columns that has the greatest total worth (the Hungarian method).
/// Only cells with a worth above zero count as a match; a row with no such cell stays `None`.
/// Deterministic: the same matrix always gives the same assignment.
fn best_assignment(worth: &[Vec<f64>], columns: usize) -> Vec<Option<usize>> {
    let rows = worth.len();
    let size = rows.max(columns);
    // The method minimises a cost over a square table, so the worth is negated and the table is
    // padded with zero-worth cells.
    let cost = |row: usize, column: usize| -> f64 {
        if row < rows && column < columns {
            -worth[row][column]
        } else {
            0.0
        }
    };
    let mut u = vec![0.0; size + 1];
    let mut v = vec![0.0; size + 1];
    let mut owner = vec![0usize; size + 1];
    let mut way = vec![0usize; size + 1];
    for row in 1..=size {
        owner[0] = row;
        let mut column = 0;
        let mut min_to = vec![f64::INFINITY; size + 1];
        let mut used = vec![false; size + 1];
        loop {
            used[column] = true;
            let current = owner[column];
            let mut delta = f64::INFINITY;
            let mut next = 0;
            for j in 1..=size {
                if used[j] {
                    continue;
                }
                let reduced = cost(current - 1, j - 1) - u[current] - v[j];
                if reduced < min_to[j] {
                    min_to[j] = reduced;
                    way[j] = column;
                }
                if min_to[j] < delta {
                    delta = min_to[j];
                    next = j;
                }
            }
            for j in 0..=size {
                if used[j] {
                    u[owner[j]] += delta;
                    v[j] -= delta;
                } else {
                    min_to[j] -= delta;
                }
            }
            column = next;
            if owner[column] == 0 {
                break;
            }
        }
        loop {
            let previous = way[column];
            owner[column] = owner[previous];
            column = previous;
            if column == 0 {
                break;
            }
        }
    }
    let mut assigned = vec![None; rows];
    for column in 1..=size {
        let row = owner[column];
        if row >= 1 && row <= rows && column <= columns && worth[row - 1][column - 1] > 0.0 {
            assigned[row - 1] = Some(column - 1);
        }
    }
    assigned
}
