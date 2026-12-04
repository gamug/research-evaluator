//! The change report of one section (FR-027): the model reads the two versions of the section and
//! the evaluation each one received, and returns a short summary of what improved, what got worse
//! and what is still open. One call per changed section; the prompt holds that section only
//! (adr-020). The provider reads the API key itself, so nothing here handles one.

use std::time::Duration;

use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::llm::{CompletionRequest, LlmProvider};
use crate::skill::retry::{with_retries_after, StepError};
use crate::skill::schema::{split_version, Prompt, SchemaError, StepResult};
use crate::skill::ReportLanguage;

/// How many times a report is tried: once, and once more after an answer in the wrong format.
pub const ATTEMPTS: u32 = 2;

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
            "score": side.evaluation.map(|e| e.score),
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
