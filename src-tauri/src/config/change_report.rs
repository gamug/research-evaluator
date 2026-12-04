//! The change report of one section (FR-027): the model reads the two versions of the section and
//! the evaluation each one received, and returns a short summary of what improved, what got worse
//! and what is still open. One call per changed section; the prompt holds that section only
//! (adr-020). The provider reads the API key itself, so nothing here handles one.

use std::collections::{BTreeMap, HashSet};
use std::sync::Mutex;
use std::time::Duration;

use rusqlite::params;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use super::compare::{compare_revisions, Comparison, SectionChange};
use super::revision_text::section_texts;
use super::store::Store;
use crate::llm::{CompletionRequest, LlmError, LlmProvider};
use crate::skill::cost::estimate_calls;
use crate::skill::retry::{with_retries_after, StepError};
use crate::skill::schema::{split_version, Prompt, SchemaError, StepResult};
use crate::skill::ReportLanguage;

/// How many times a report is tried: once, and once more after an answer in the wrong format.
pub const ATTEMPTS: u32 = 2;

/// The most text, in characters, of the two versions together that one request carries. Two
/// versions of a longer section are refused before any call is made, because the model could not
/// read them in one request. About 20,000 words together, which leaves the model's context (64K
/// tokens) room for the instructions, the evaluations and the answer, even in Spanish.
pub const MAX_SECTION_CHARS: usize = 120_000;

/// The validated report of one section.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ChangeReport {
    pub summary: String,
    pub improvements: Vec<String>,
    pub regressions: Vec<String>,
    pub open_issues: Vec<String>,
}

/// One version of the section, with the evaluation it received (none when it was not evaluated,
/// or when the section did not exist in that version).
#[derive(Debug, Clone, Copy)]
pub struct SideInput<'a> {
    pub text: &'a str,
    pub evaluation: Option<&'a StepResult>,
}

/// Everything one call sends: the section's key and its two versions.
#[derive(Debug, Clone, Copy)]
pub struct SectionInput<'a> {
    /// The section key, such as `problem`.
    pub section: &'a str,
    pub older: SideInput<'a>,
    pub newer: SideInput<'a>,
}

/// The prompt, compiled into the application.
pub fn load_prompt() -> Prompt {
    split_version(include_str!(
        "../../../skills/research-evaluator/prompts/compare-section.md"
    ))
}

/// The instructions: the versioned prompt with the trusted values filled in, and the language
/// stated again at the end so it is the last thing the model reads. They carry no document text.
pub fn system_prompt(language: ReportLanguage) -> String {
    let body = load_prompt()
        .body
        .replace("{report_language}", language.code());
    format!(
        "{body}

Write the summary, improvements, regressions and open issues in {}.",
        language.name()
    )
}

/// What the user message carries: the section and its two versions and nothing else. The text
/// travels inside this JSON, so it cannot add to the instructions.
fn payload(language: ReportLanguage, input: &SectionInput<'_>) -> serde_json::Value {
    let side = |side: &SideInput<'_>| {
        json!({
            "text": side.text,
            // Scores are stored as f32; two decimals hide the widening noise (4.2, not 4.19999981).
            "score": side.evaluation.map(|e| (f64::from(e.score) * 100.0).round() / 100.0),
            "justification": side.evaluation.map(|e| e.justification.as_str()),
            "recommendations": side.evaluation.map(|e| e.recommendations.clone()),
        })
    };
    json!({
        "task": "compare_section",
        "report_language": language.code(),
        "section": input.section,
        "older": side(&input.older),
        "newer": side(&input.newer),
    })
}

/// Parses and validates a model answer: exactly one JSON object with the four fields, a summary
/// that is not blank, and no blank item. Empty lists are fine. Errors never quote the answer.
pub fn parse_report(json: &str) -> Result<ChangeReport, SchemaError> {
    let report: ChangeReport = serde_json::from_str(json.trim()).map_err(|error| {
        SchemaError::Invalid(
            match error.classify() {
                serde_json::error::Category::Syntax => "not valid JSON",
                serde_json::error::Category::Eof => "cut short",
                serde_json::error::Category::Data => "wrong fields or types",
                serde_json::error::Category::Io => "unreadable",
            }
            .to_owned(),
        )
    })?;
    if report.summary.trim().is_empty() {
        return Err(SchemaError::EmptySummary);
    }
    let blank = |items: &[String]| items.iter().any(|item| item.trim().is_empty());
    if blank(&report.improvements) || blank(&report.regressions) || blank(&report.open_issues) {
        return Err(SchemaError::BlankItem);
    }
    Ok(report)
}

/// Asks the model for the change report of one section. An answer in the wrong format is asked
/// for once more; a failure that cannot pass (such as a rejected key) ends it at once.
pub async fn write_change_report<P: LlmProvider>(
    provider: &P,
    language: ReportLanguage,
    input: &SectionInput<'_>,
    base_delay: Duration,
) -> Result<ChangeReport, StepError> {
    let length = input.older.text.chars().count() + input.newer.text.chars().count();
    if length > MAX_SECTION_CHARS {
        return Err(StepError::Llm(LlmError::Other(
            "This section is too long to compare in one request.".to_owned(),
        )));
    }
    let request = CompletionRequest {
        system: system_prompt(language),
        user: payload(language, input).to_string(),
    };
    with_retries_after(ATTEMPTS, base_delay, || async {
        let answer = provider.complete(&request).await.map_err(StepError::Llm)?;
        parse_report(&answer).map_err(StepError::Schema)
    })
    .await
}

/// The step whose evaluation covers a section, by the section key the hashes use.
fn step_key(section: &str) -> &str {
    match section {
        "literature_review" => "literature",
        other => other,
    }
}

/// The stored evaluation of the step that reads `section`, when there is one with a result.
fn evaluation_of(payload: &Value, section: &str) -> Option<StepResult> {
    let step = step_key(section);
    payload["steps"]
        .as_array()?
        .iter()
        .find(|s| s["step"] == step)
        .and_then(|found| serde_json::from_value(found["result"].clone()).ok())
}

/// One side of a comparison, loaded once for all its sections.
struct Side {
    payload: Value,
    texts: BTreeMap<String, String>,
}

impl Side {
    fn load(store: &Store, revision_id: i64) -> Result<Self, String> {
        let payload: String = store
            .with_connection(|connection| {
                connection.query_row(
                    "SELECT payload FROM revisions WHERE id = ?1",
                    [revision_id],
                    |row| row.get(0),
                )
            })
            .map_err(|error| error.to_string())?;
        Ok(Self {
            payload: serde_json::from_str(&payload)
                .map_err(|_| "The stored revision could not be read.".to_owned())?,
            texts: section_texts(store, revision_id)?,
        })
    }
}

/// The two revisions in the order older, newer, by date and then by number, so a pair has one key
/// and the prompt's "older" is always the older.
pub fn ordered(store: &Store, a: i64, b: i64) -> Result<(i64, i64), String> {
    let comparison = compare_revisions(store, a, b)?;
    let key = |r: &super::compare::RevisionRef| (r.created_at.clone(), r.revision_id);
    Ok(if key(&comparison.b) < key(&comparison.a) {
        (b, a)
    } else {
        (a, b)
    })
}

/// A comparison of the pair that has text on both sides, or the reason it has not.
fn comparison_with_text(store: &Store, older: i64, newer: i64) -> Result<Comparison, String> {
    let comparison = compare_revisions(store, older, newer)?;
    if !comparison.text_available {
        return Err(comparison.text_note.unwrap_or_else(|| {
            "A revision has no stored text, so no change report can be written.".to_owned()
        }));
    }
    Ok(comparison)
}

/// The sections that have a report to write: changed, added or removed, with text on both sides.
fn changed_sections(comparison: &Comparison) -> Vec<String> {
    comparison
        .sections
        .iter()
        .filter(|s| s.change != SectionChange::Unchanged && s.diff.is_some())
        .map(|s| s.section.clone())
        .collect()
}

/// What a report is stored as: the prompt version and language it was written with, and the
/// report itself.
#[derive(Debug, Serialize, Deserialize)]
struct StoredReport {
    prompt_version: String,
    language: String,
    report: ChangeReport,
}

/// The outcome for one section: its report, or why it has none.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SectionReport {
    pub section: String,
    pub report: Option<ChangeReport>,
    /// A reason that is safe to show; never the model's answer.
    pub error: Option<String>,
    /// The language code the report was written in, so the window can say when it is not the
    /// language now chosen. `None` when there is no report.
    pub language: Option<String>,
    /// The report was already stored, so no call was made.
    pub reused: bool,
}

/// The reports already stored for the pair, in the order the sections are read. Free: no call.
pub fn stored_change_reports(store: &Store, a: i64, b: i64) -> Result<Vec<SectionReport>, String> {
    let (older, newer) = ordered(store, a, b)?;
    let rows: Vec<(String, String)> = store
        .with_connection(|connection| {
            let mut statement = connection.prepare(
                "SELECT section, report FROM comparison_reports
                  WHERE revision_a = ?1 AND revision_b = ?2",
            )?;
            let rows =
                statement.query_map(params![older, newer], |row| Ok((row.get(0)?, row.get(1)?)))?;
            rows.collect()
        })
        .map_err(|error| error.to_string())?;
    let mut by_section: BTreeMap<String, (String, ChangeReport)> = BTreeMap::new();
    for (section, json) in rows {
        // A row that cannot be read is treated as missing, so the report is written again.
        if let Ok(stored) = serde_json::from_str::<StoredReport>(&json) {
            by_section.insert(section, (stored.language, stored.report));
        }
    }
    let comparison = compare_revisions(store, older, newer)?;
    Ok(comparison
        .sections
        .iter()
        .filter_map(|s| {
            by_section
                .remove(&s.section)
                .map(|(language, report)| SectionReport {
                    section: s.section.clone(),
                    report: Some(report),
                    error: None,
                    language: Some(language),
                    reused: true,
                })
        })
        .collect())
}

/// What writing the reports of a comparison will cost, known before any call.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ReportEstimate {
    /// The sections that will be sent, one call each.
    pub sections: Vec<String>,
    pub calls: usize,
    /// Reports already stored, which cost nothing.
    pub reused: usize,
    pub input_tokens: u64,
    pub output_tokens: u64,
    pub usd: f64,
}

/// The number of calls, tokens and dollars of the reports that are still to be written.
pub fn estimate_change_reports(store: &Store, a: i64, b: i64) -> Result<ReportEstimate, String> {
    let (older, newer) = ordered(store, a, b)?;
    let comparison = comparison_with_text(store, older, newer)?;
    let stored: HashSet<String> = stored_change_reports(store, older, newer)?
        .into_iter()
        .map(|s| s.section)
        .collect();
    let (side_a, side_b) = (Side::load(store, older)?, Side::load(store, newer)?);
    let instructions = system_prompt(ReportLanguage::En).chars().count();
    let mut sections = Vec::new();
    let mut sizes = Vec::new();
    for section in changed_sections(&comparison) {
        if stored.contains(&section) {
            continue;
        }
        let input = section_input(&side_a, &side_b, &section);
        sizes.push(
            instructions
                + payload(ReportLanguage::En, &input.borrow())
                    .to_string()
                    .chars()
                    .count(),
        );
        sections.push(section);
    }
    let (input_tokens, output_tokens, usd) = estimate_calls(&sizes);
    Ok(ReportEstimate {
        calls: sections.len(),
        reused: stored.len(),
        sections,
        input_tokens,
        output_tokens,
        usd,
    })
}

/// The text and evaluations of a section on both sides, owned so they can be borrowed as a
/// [`SectionInput`].
struct OwnedInput {
    section: String,
    older: (String, Option<StepResult>),
    newer: (String, Option<StepResult>),
}

impl OwnedInput {
    fn borrow(&self) -> SectionInput<'_> {
        SectionInput {
            section: &self.section,
            older: SideInput {
                text: &self.older.0,
                evaluation: self.older.1.as_ref(),
            },
            newer: SideInput {
                text: &self.newer.0,
                evaluation: self.newer.1.as_ref(),
            },
        }
    }
}

fn section_input(older: &Side, newer: &Side, section: &str) -> OwnedInput {
    let side = |side: &Side| {
        (
            side.texts.get(section).cloned().unwrap_or_default(),
            evaluation_of(&side.payload, section),
        )
    };
    OwnedInput {
        section: section.to_owned(),
        older: side(older),
        newer: side(newer),
    }
}

/// Where a section's report stands while the reports are written.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ReportStatus {
    Pending,
    Running,
    Done,
    Failed,
}

/// One change of status, sent to the window as the reports are written.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ReportProgress {
    /// The pair the report belongs to, older first.
    pub revision_a: i64,
    pub revision_b: i64,
    pub section: String,
    pub status: ReportStatus,
}

/// Remembers which pairs of revisions have reports being written, so two clicks do not pay twice.
#[derive(Default)]
pub struct ReportLock {
    running: Mutex<HashSet<(i64, i64)>>,
}

/// Holds a pair of revisions in a [`ReportLock`] until it is dropped.
pub struct ReportGuard<'a> {
    lock: &'a ReportLock,
    pair: (i64, i64),
}

impl ReportLock {
    /// Takes the pair, or `None` when reports for it are already being written.
    pub fn acquire(&self, older: i64, newer: i64) -> Option<ReportGuard<'_>> {
        let mut running = self.running.lock().unwrap_or_else(|p| p.into_inner());
        // `then`, not `then_some`: a guard built for a pair that was already taken would, when
        // dropped, release the other holder's claim (and wait for the mutex held right here).
        running.insert((older, newer)).then(|| ReportGuard {
            lock: self,
            pair: (older, newer),
        })
    }
}

impl Drop for ReportGuard<'_> {
    fn drop(&mut self) {
        self.lock
            .running
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .remove(&self.pair);
    }
}

/// Writes the change report of every changed section that has none stored: one call each, none for
/// an unchanged section, and none at all unless `confirmed` is true (the reports of a pair that
/// are all stored need no confirmation, because they cost nothing). Each report is stored as soon
/// as it is valid, so a section that fails does not lose the others, and writing again calls only
/// the sections that have no report. A rejected key stops the remaining calls.
#[allow(clippy::too_many_arguments)]
pub async fn write_change_reports<P: LlmProvider>(
    store: &Store,
    provider: &P,
    a: i64,
    b: i64,
    language: ReportLanguage,
    confirmed: bool,
    base_delay: Duration,
    on_progress: &(dyn Fn(ReportProgress) + Sync),
    lock: &ReportLock,
) -> Result<Vec<SectionReport>, String> {
    let (older, newer) = ordered(store, a, b)?;
    let estimate = estimate_change_reports(store, older, newer)?;
    if estimate.calls > 0 && !confirmed {
        return Err(format!(
            "Confirmation is required: writing the reports makes {} call{} (estimated ${:.2}).",
            estimate.calls,
            if estimate.calls == 1 { "" } else { "s" },
            estimate.usd
        ));
    }
    let Some(_guard) = lock.acquire(older, newer) else {
        return Err("The reports for these revisions are already being written.".to_owned());
    };
    let comparison = comparison_with_text(store, older, newer)?;
    let mut stored: BTreeMap<String, SectionReport> = stored_change_reports(store, older, newer)?
        .into_iter()
        .map(|s| (s.section.clone(), s))
        .collect();
    let (side_a, side_b) = (Side::load(store, older)?, Side::load(store, newer)?);
    let sections = changed_sections(&comparison);
    let progress = |section: &str, status| {
        on_progress(ReportProgress {
            revision_a: older,
            revision_b: newer,
            section: section.to_owned(),
            status,
        });
    };
    // Every section that will be written is announced before the first call.
    for section in sections.iter().filter(|s| !stored.contains_key(*s)) {
        progress(section, ReportStatus::Pending);
    }
    let mut outcome = Vec::new();
    let mut key_rejected = false;
    for section in &sections {
        if let Some(kept) = stored.remove(section) {
            outcome.push(kept);
            continue;
        }
        let result = if key_rejected {
            Err(StepError::Llm(LlmError::Unauthorized))
        } else {
            progress(section, ReportStatus::Running);
            let input = section_input(&side_a, &side_b, section);
            write_change_report(provider, language, &input.borrow(), base_delay).await
        };
        match result {
            // A report that cannot be stored is a failed section, not a failed run: the others
            // still get their calls and the window still learns the outcome of each.
            Ok(report) if save_report(store, older, newer, section, language, &report).is_err() => {
                progress(section, ReportStatus::Failed);
                outcome.push(SectionReport {
                    section: section.clone(),
                    report: None,
                    error: Some("The report was written but could not be saved.".to_owned()),
                    language: None,
                    reused: false,
                });
            }
            Ok(report) => {
                progress(section, ReportStatus::Done);
                outcome.push(SectionReport {
                    section: section.clone(),
                    report: Some(report),
                    error: None,
                    language: Some(language.code().to_owned()),
                    reused: false,
                });
            }
            Err(error) => {
                key_rejected |= error == StepError::Llm(LlmError::Unauthorized);
                progress(section, ReportStatus::Failed);
                outcome.push(SectionReport {
                    section: section.clone(),
                    report: None,
                    error: Some(error.to_string()),
                    language: None,
                    reused: false,
                });
            }
        }
    }
    Ok(outcome)
}

fn save_report(
    store: &Store,
    older: i64,
    newer: i64,
    section: &str,
    language: ReportLanguage,
    report: &ChangeReport,
) -> Result<(), String> {
    let stored = serde_json::to_string(&StoredReport {
        prompt_version: load_prompt().version,
        language: language.code().to_owned(),
        report: report.clone(),
    })
    .map_err(|error| error.to_string())?;
    store
        .with_connection(|connection| {
            connection.execute(
                "INSERT OR REPLACE INTO comparison_reports (revision_a, revision_b, section, report)
                 VALUES (?1, ?2, ?3, ?4)",
                params![older, newer, section, stored],
            )
        })
        .map(|_| ())
        .map_err(|error| error.to_string())
}
