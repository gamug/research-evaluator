//! What a step must return, and the prompts that ask for it. The rules follow
//! `skills/research-evaluator/references/step-contract.json`.

use std::fmt;

use serde::{Deserialize, Serialize};

use super::Step;

/// The validated answer of one step.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StepResult {
    /// From 0 to 5.
    pub score: f32,
    pub justification: String,
    /// Quotes from the text the step read; at least one.
    pub evidence: Vec<String>,
    pub recommendations: Vec<String>,
}

/// Why a model answer was refused. Messages never contain the answer, which can hold document
/// text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SchemaError {
    /// Not a single JSON object of the expected shape (prose, fences, extra or missing fields).
    Invalid(String),
    ScoreOutOfRange,
    EmptyJustification,
    /// A change report with no summary.
    EmptySummary,
    MissingEvidence,
    BlankItem,
}

impl fmt::Display for SchemaError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Invalid(reason) => {
                write!(f, "The answer was not in the expected format ({reason}).")
            }
            Self::ScoreOutOfRange => write!(f, "The score was not between 0 and 5."),
            Self::EmptyJustification => write!(f, "The answer had no justification."),
            Self::EmptySummary => write!(f, "The answer had no summary."),
            Self::MissingEvidence => write!(f, "The answer had no evidence."),
            Self::BlankItem => write!(
                f,
                "The answer had an empty evidence or recommendation item."
            ),
        }
    }
}

impl std::error::Error for SchemaError {}

impl StepResult {
    /// Parses and validates a model answer. The answer must be exactly one JSON object: no
    /// prose, no code fence, no extra field.
    pub fn parse(json: &str) -> Result<Self, SchemaError> {
        let result: StepResult = serde_json::from_str(json.trim()).map_err(|error| {
            // Only the kind of failure is kept: serde's own text can quote the input.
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
        if !(0.0..=5.0).contains(&result.score) {
            return Err(SchemaError::ScoreOutOfRange);
        }
        if result.justification.trim().is_empty() {
            return Err(SchemaError::EmptyJustification);
        }
        if result.evidence.iter().all(|quote| quote.trim().is_empty()) {
            return Err(SchemaError::MissingEvidence);
        }
        if result.evidence.iter().any(|quote| quote.trim().is_empty())
            || result
                .recommendations
                .iter()
                .any(|item| item.trim().is_empty())
        {
            return Err(SchemaError::BlankItem);
        }
        Ok(result)
    }
}

/// A step's prompt: its version and its instructions.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Prompt {
    /// From the `version:` line, such as `1.0.0`.
    pub version: String,
    /// The instructions, without the version line. `{report_language}` and the other
    /// placeholders are filled when the request is built.
    pub body: String,
}

/// The prompt of `step`, compiled into the application.
pub fn load_prompt(step: Step) -> Prompt {
    let source = match step {
        Step::Problem => include_str!("../../../skills/research-evaluator/prompts/problem.md"),
        Step::Objectives => {
            include_str!("../../../skills/research-evaluator/prompts/objectives.md")
        }
        Step::LiteratureReview => {
            include_str!("../../../skills/research-evaluator/prompts/literature.md")
        }
        Step::Methodology => {
            include_str!("../../../skills/research-evaluator/prompts/methodology.md")
        }
        Step::Results => include_str!("../../../skills/research-evaluator/prompts/results.md"),
        Step::Conclusions => {
            include_str!("../../../skills/research-evaluator/prompts/conclusions.md")
        }
        Step::Consistency => {
            include_str!("../../../skills/research-evaluator/prompts/consistency.md")
        }
    };
    split_version(source)
}

/// Splits `version: x.y.z` from the instructions. A prompt without the line is a packaging
/// mistake that the test `every_step_has_a_versioned_prompt` catches; the version is then empty.
pub(crate) fn split_version(source: &str) -> Prompt {
    let source = source.replace("\r\n", "\n");
    let (first, rest) = source.split_once('\n').unwrap_or((source.as_str(), ""));
    match first.trim().strip_prefix("version:") {
        Some(version) => Prompt {
            version: version.trim().to_owned(),
            body: rest.trim_start_matches('\n').to_owned(),
        },
        None => Prompt {
            version: String::new(),
            body: source.clone(),
        },
    }
}
