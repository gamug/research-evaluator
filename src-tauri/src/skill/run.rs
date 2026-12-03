//! Runs the evaluation steps in order. Each of the first six steps sends the provider only its
//! own section; the last one sends the justifications of the steps that succeeded (adr-013). A
//! step whose section was not found makes no call. Every step reports on its own, so one
//! failure never hides the others.

use std::fmt;

use serde_json::json;

use super::schema::{load_prompt, SchemaError, StepResult};
use super::{ReportLanguage, Step};
use crate::llm::{CompletionRequest, LlmError, LlmProvider};
use crate::parser::metrics::{compute_metrics, Metrics};
use crate::parser::model::{Document, SectionPresence};

/// Why a step has no result.
#[derive(Debug, Clone, PartialEq)]
pub enum StepError {
    /// The document has no section for this step (or, for the last step, no other step
    /// succeeded), so no call was made (adr-007).
    NotFound,
    /// The provider failed.
    Llm(LlmError),
    /// The provider answered, but not in the format the step requires.
    Schema(SchemaError),
}

impl fmt::Display for StepError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotFound => write!(f, "Not found"),
            Self::Llm(error) => write!(f, "{error}"),
            Self::Schema(error) => write!(f, "{error}"),
        }
    }
}

/// The outcome of every step, in the order they ran.
#[derive(Debug, Clone, PartialEq)]
pub struct EvaluationRun {
    pub steps: Vec<(Step, Result<StepResult, StepError>)>,
}

/// Runs all seven steps. One attempt per step; retries are added around this call.
pub async fn evaluate_document<P: LlmProvider>(
    doc: &Document,
    provider: &P,
    language: ReportLanguage,
) -> EvaluationRun {
    let metrics = compute_metrics(doc);
    let mut steps: Vec<(Step, Result<StepResult, StepError>)> = Vec::new();

    for step in Step::ALL {
        let outcome = match step.section_kind() {
            Some(kind) => match doc.section(kind) {
                SectionPresence::Found(section) if !section.text.trim().is_empty() => {
                    let payload = json!({
                        "step": step.key(),
                        "report_language": language.code(),
                        "document_language_hint": "unknown",
                        "section_title": section.title,
                        "section_text": section.text,
                        "metrics": metrics_json(&metrics),
                    });
                    run_step(provider, step, language, &payload).await
                }
                // A heading with nothing under it has nothing to judge.
                _ => Err(StepError::NotFound),
            },
            None => {
                let previous: Vec<_> = steps
                    .iter()
                    .filter_map(|(step, result)| {
                        result.as_ref().ok().map(|result| {
                            json!({
                                "step": step.key(),
                                "score": result.score,
                                "justification": result.justification,
                            })
                        })
                    })
                    .collect();
                if previous.is_empty() {
                    Err(StepError::NotFound)
                } else {
                    let payload = json!({
                        "step": step.key(),
                        "report_language": language.code(),
                        "document_language_hint": "unknown",
                        "previous_steps": previous,
                        "metrics": metrics_json(&metrics),
                    });
                    run_step(provider, step, language, &payload).await
                }
            }
        };
        steps.push((step, outcome));
    }
    EvaluationRun { steps }
}

/// The numbers of the step contract's `metrics` object.
fn metrics_json(metrics: &Metrics) -> serde_json::Value {
    json!({
        "words": metrics.words,
        "citations": metrics.citations,
        "tables": metrics.tables,
        "figures": metrics.figures,
        "approximate": metrics.approximate,
    })
}

/// Sends one step. The instructions carry only trusted values (the language); everything that
/// comes from the document travels inside the JSON payload of the user message, so it cannot
/// add to the instructions.
async fn run_step<P: LlmProvider>(
    provider: &P,
    step: Step,
    language: ReportLanguage,
    payload: &serde_json::Value,
) -> Result<StepResult, StepError> {
    let system = load_prompt(step)
        .body
        .replace("{report_language}", language.code())
        .replace("{document_language_hint}", "unknown");
    let request = CompletionRequest {
        system,
        user: payload.to_string(),
    };
    let answer = provider.complete(&request).await.map_err(StepError::Llm)?;
    StepResult::parse(&answer).map_err(StepError::Schema)
}
