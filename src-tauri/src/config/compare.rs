//! Comparing two revisions locally (FR-023). Only the stored scores, metrics and section hashes
//! are read: no model call, and no document text, because none is stored (adr-014, adr-016).

use std::collections::BTreeMap;

use rusqlite::OptionalExtension;
use serde::Serialize;
use serde_json::Value;

use super::finding_match::{match_findings, FindingChanges};
use super::revision_text::section_texts;
use super::section_diff::{diff_text, SectionDiff};
use super::store::Store;

/// The section keys in the order the evaluation reads them (see `parser::fingerprint`).
const SECTION_ORDER: [&str; 6] = [
    "problem",
    "objectives",
    "literature_review",
    "methodology",
    "results",
    "conclusions",
];

/// The numbers the report keeps from the local metrics.
const METRICS: [&str; 10] = [
    "pages",
    "sections",
    "words",
    "paragraphs",
    "tables",
    "figures",
    "citations",
    "references",
    "avg_paragraph_words",
    "headings",
];

/// Which revision a side of the comparison is.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct RevisionRef {
    pub revision_id: i64,
    pub created_at: String,
    pub label: Option<String>,
}

/// What a step had in one revision. A step that was not found is not a score of zero.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum StepState {
    Scored,
    NotFound,
    Failed,
    /// The revision has no such step.
    Missing,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct StepDelta {
    pub step: String,
    pub a: StepState,
    pub b: StepState,
    pub a_score: Option<f64>,
    pub b_score: Option<f64>,
    /// `b - a`, only when both sides have a score.
    pub delta: Option<f64>,
    /// The findings (recommendations) of the step, resolved, new and remaining.
    pub findings: FindingChanges,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct MetricDelta {
    pub metric: String,
    pub a: Option<f64>,
    pub b: Option<f64>,
    pub delta: Option<f64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum SectionChange {
    Changed,
    Unchanged,
    /// Only in the second revision.
    Added,
    /// Only in the first revision.
    Removed,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct SectionDelta {
    pub section: String,
    pub change: SectionChange,
    /// What changed in the text, for a section that changed, was added or was removed, when the
    /// text of the revisions it exists in was kept. `None` otherwise.
    pub diff: Option<SectionDiff>,
}

/// The comparison of revision `a` with revision `b`; every delta is `b - a`.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Comparison {
    pub a: RevisionRef,
    pub b: RevisionRef,
    pub overall_a: Option<f64>,
    pub overall_b: Option<f64>,
    pub overall_delta: Option<f64>,
    pub steps: Vec<StepDelta>,
    pub metrics: Vec<MetricDelta>,
    pub sections: Vec<SectionDelta>,
    /// Whether the text of both revisions was kept, so that the changes can be shown paragraph by
    /// paragraph. When it was not, the comparison still works from the stored hashes.
    pub text_available: bool,
    /// Why the text changes are missing, when `text_available` is false.
    pub text_note: Option<String>,
}

struct Loaded {
    project_id: Option<i64>,
    reference: RevisionRef,
    overall: Option<f64>,
    payload: Value,
    sections: BTreeMap<String, String>,
}

/// Scores are stored as `f32`; two decimals hide the widening noise (4.2 is not 4.19999981).
fn round2(value: f64) -> f64 {
    (value * 100.0).round() / 100.0
}

fn difference(a: Option<f64>, b: Option<f64>) -> Option<f64> {
    Some(round2(b? - a?))
}

fn load(store: &Store, id: i64) -> Result<Loaded, String> {
    let row = store
        .with_connection(|connection| {
            connection
                .query_row(
                    "SELECT created_at, label, overall, payload, section_hashes, project_id
                     FROM revisions WHERE id = ?1",
                    [id],
                    |row| {
                        Ok((
                            row.get::<_, String>(0)?,
                            row.get::<_, Option<String>>(1)?,
                            row.get::<_, Option<f64>>(2)?,
                            row.get::<_, String>(3)?,
                            row.get::<_, String>(4)?,
                            row.get::<_, Option<i64>>(5)?,
                        ))
                    },
                )
                .optional()
        })
        .map_err(|error| error.to_string())?;
    let (created_at, label, overall, payload, hashes, project_id) =
        row.ok_or_else(|| "The revision does not exist.".to_owned())?;
    let unreadable = |_| "The stored revision could not be read.".to_owned();
    Ok(Loaded {
        project_id,
        reference: RevisionRef {
            revision_id: id,
            created_at,
            label,
        },
        overall: overall.map(round2),
        payload: serde_json::from_str(&payload).map_err(unreadable)?,
        sections: serde_json::from_str(&hashes).map_err(unreadable)?,
    })
}

/// The findings of a step: the recommendations of its stored result. A step that was not found,
/// failed or is missing has none.
fn findings_of(payload: &Value, step: &str) -> Vec<String> {
    payload["steps"]
        .as_array()
        .and_then(|steps| steps.iter().find(|s| s["step"] == step))
        .and_then(|found| found["result"]["recommendations"].as_array())
        .map(|items| {
            items
                .iter()
                .filter_map(|item| item.as_str().map(str::to_owned))
                .collect()
        })
        .unwrap_or_default()
}

fn step_state(payload: &Value, step: &str) -> (StepState, Option<f64>) {
    let found = payload["steps"]
        .as_array()
        .and_then(|steps| steps.iter().find(|s| s["step"] == step));
    let Some(found) = found else {
        return (StepState::Missing, None);
    };
    if let Some(score) = found["result"]["score"].as_f64() {
        (StepState::Scored, Some(round2(score)))
    } else if found["not_found"] == true {
        (StepState::NotFound, None)
    } else {
        (StepState::Failed, None)
    }
}

/// The text difference of one section, when it changed and the text of both revisions was kept.
/// A revision whose text was kept but that has nothing under this section had it empty (a heading
/// with no body), so the other side's text is all added or all removed. `None` means only that
/// the text of a revision was not kept at all.
fn text_diff(
    a: &BTreeMap<String, String>,
    b: &BTreeMap<String, String>,
    section: &str,
    change: SectionChange,
) -> Option<SectionDiff> {
    if change == SectionChange::Unchanged || a.is_empty() || b.is_empty() {
        return None;
    }
    let text = |side: &'_ BTreeMap<String, String>| {
        side.get(section).map_or("", String::as_str).to_owned()
    };
    Some(diff_text(&text(a), &text(b)))
}

/// Compares revision `a` with revision `b`. Everything is read from the database.
pub fn compare_revisions(store: &Store, a: i64, b: i64) -> Result<Comparison, String> {
    if a == b {
        return Err("Choose two different revisions to compare.".to_owned());
    }
    let (left, right) = (load(store, a)?, load(store, b)?);
    if left.project_id.is_none() || right.project_id.is_none() {
        return Err(
            "A revision that is not in a project cannot be compared. Move it to a project first."
                .to_owned(),
        );
    }
    if left.project_id != right.project_id {
        return Err(
            "These revisions belong to different projects, so they cannot be compared.".to_owned(),
        );
    }

    // The steps of both revisions, in the order the first one that has them lists them.
    let mut names: Vec<String> = Vec::new();
    for payload in [&left.payload, &right.payload] {
        for step in payload["steps"].as_array().into_iter().flatten() {
            if let Some(name) = step["step"].as_str() {
                if !names.iter().any(|n| n == name) {
                    names.push(name.to_owned());
                }
            }
        }
    }
    let steps = names
        .into_iter()
        .map(|step| {
            let (state_a, score_a) = step_state(&left.payload, &step);
            let (state_b, score_b) = step_state(&right.payload, &step);
            let findings = match_findings(
                &findings_of(&left.payload, &step),
                &findings_of(&right.payload, &step),
            );
            StepDelta {
                step,
                a: state_a,
                b: state_b,
                a_score: score_a,
                b_score: score_b,
                delta: difference(score_a, score_b),
                findings,
            }
        })
        .collect();

    let metrics = METRICS
        .iter()
        .map(|name| {
            let a = left.payload["metrics"][*name].as_f64().map(round2);
            let b = right.payload["metrics"][*name].as_f64().map(round2);
            MetricDelta {
                metric: (*name).to_owned(),
                a,
                b,
                delta: difference(a, b),
            }
        })
        .collect();

    // Each revision's text is read once, however many sections changed.
    let (text_a, text_b) = (section_texts(store, a)?, section_texts(store, b)?);
    let sections: Vec<SectionDelta> = SECTION_ORDER
        .iter()
        .filter_map(|key| {
            let change = match (left.sections.get(*key), right.sections.get(*key)) {
                (Some(x), Some(y)) if x == y => SectionChange::Unchanged,
                (Some(_), Some(_)) => SectionChange::Changed,
                (None, Some(_)) => SectionChange::Added,
                (Some(_), None) => SectionChange::Removed,
                (None, None) => return None,
            };
            let diff = text_diff(&text_a, &text_b, key, change);
            Some(SectionDelta {
                section: (*key).to_owned(),
                change,
                diff,
            })
        })
        .collect();

    // A revision is named as the list names it, so the user knows which one to add text to.
    let name = |side: &Loaded| {
        let label = side
            .reference
            .label
            .as_deref()
            .map(str::trim)
            .filter(|l| !l.is_empty())
            .map_or_else(
                || format!("Revision #{}", side.reference.revision_id),
                str::to_owned,
            );
        let day: String = side.reference.created_at.chars().take(10).collect();
        format!("\"{label}\" ({day})")
    };
    let text_note = match (text_a.is_empty(), text_b.is_empty()) {
        (false, false) => None,
        (true, true) => Some(
            "Neither revision has stored text, so only which sections changed is shown, not how. Add the text from each file in the revision list."
                .to_owned(),
        ),
        (true, false) => Some(format!(
            "The revision {} has no stored text, so only which sections changed is shown, not how. Add its text from the file in the revision list.",
            name(&left)
        )),
        (false, true) => Some(format!(
            "The revision {} has no stored text, so only which sections changed is shown, not how. Add its text from the file in the revision list.",
            name(&right)
        )),
    };
    Ok(Comparison {
        text_available: text_note.is_none(),
        text_note,
        overall_delta: difference(left.overall, right.overall),
        overall_a: left.overall,
        overall_b: right.overall,
        a: left.reference,
        b: right.reference,
        steps,
        metrics,
        sections,
    })
}
