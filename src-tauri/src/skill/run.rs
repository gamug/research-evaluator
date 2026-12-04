//! Runs the evaluation steps in order. Each of the first six steps sends the provider only its
//! own section; the last one sends the justifications of the steps that succeeded (adr-013). A
//! step whose section was not found makes no call. Every step reports on its own, so one
//! failure never hides the others.

use std::time::Duration;

use serde::Serialize;
use serde_json::json;

use super::progress::{Observer, Progress, StepStatus};
pub use super::retry::StepError;
use super::retry::{with_retries_after, ATTEMPTS, BASE_DELAY};
use super::rubric::overall_score;
use super::schema::{load_prompt, StepResult};
use super::{ReportLanguage, Step};
use crate::llm::{CompletionRequest, LlmError, LlmProvider};
use crate::parser::metrics::{compute_metrics, Metrics};
use crate::parser::model::{Document, SectionPresence};

/// The outcome of every step, in the order they ran.
#[derive(Debug, Clone, PartialEq)]
pub struct EvaluationRun {
    pub steps: Vec<(Step, Result<StepResult, StepError>)>,
}

impl EvaluationRun {
    /// The steps that failed (a missing section is not a failure), in order.
    pub fn failed_steps(&self) -> Vec<Step> {
        self.steps
            .iter()
            .filter(|(_, result)| matches!(result, Err(error) if *error != StepError::NotFound))
            .map(|(step, _)| *step)
            .collect()
    }

    /// The overall score, or `None` while any step has failed (a partial run is never shown as
    /// a final result) or when no step has a score. Missing sections are left out (adr-007).
    pub fn overall_score(&self) -> Option<f32> {
        if !self.failed_steps().is_empty() {
            return None;
        }
        let scores: Vec<(Step, f32)> = self
            .steps
            .iter()
            .filter_map(|(step, result)| result.as_ref().ok().map(|r| (*step, r.score)))
            .collect();
        overall_score(&scores)
    }

    /// The run as the frontend receives it, with the metrics of `doc` and the report language.
    pub fn report(&self, doc: &Document, language: ReportLanguage) -> RunReport {
        RunReport {
            metrics: compute_metrics(doc),
            language: language.code().to_owned(),
            save_error: None,
            revision_id: None,
            steps: self
                .steps
                .iter()
                .map(|(step, result)| StepReport {
                    step: *step,
                    result: result.as_ref().ok().cloned(),
                    error: result.as_ref().err().map(ToString::to_string),
                    not_found: matches!(result, Err(StepError::NotFound)),
                })
                .collect(),
            overall: self.overall_score(),
        }
    }
}

/// One step as the frontend sees it.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct StepReport {
    pub step: Step,
    pub result: Option<StepResult>,
    /// A reason that is safe to show; never the model's answer.
    pub error: Option<String>,
    /// The section was not found, so the step was left out of the score.
    pub not_found: bool,
}

/// A run as the frontend sees it.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct RunReport {
    pub steps: Vec<StepReport>,
    /// `None` while a step has failed or when nothing could be scored.
    pub overall: Option<f32>,
    /// The numbers computed locally from the document.
    pub metrics: Metrics,
    /// The language the evaluation text is written in: `en` or `es`.
    pub language: String,
    /// Why the evaluation could not be saved, when saving failed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub save_error: Option<String>,
    /// The revision this evaluation was stored as, once it is complete and stored.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub revision_id: Option<i64>,
}

/// Runs all seven steps. A step that fails in a way that can pass on its own is tried up to
/// three times, with a growing pause between the tries (see [`super::retry`]).
pub async fn evaluate_document<P: LlmProvider>(
    doc: &Document,
    provider: &P,
    language: ReportLanguage,
) -> EvaluationRun {
    evaluate_document_with_delay(doc, provider, language, BASE_DELAY).await
}

/// Like [`evaluate_document`] with a custom first pause between tries.
pub async fn evaluate_document_with_delay<P: LlmProvider>(
    doc: &Document,
    provider: &P,
    language: ReportLanguage,
    base_delay: Duration,
) -> EvaluationRun {
    evaluate_document_observed(doc, provider, language, base_delay, &Observer::silent()).await
}

/// Like [`evaluate_document_with_delay`], reporting each step to `observer` and stopping before
/// the next step once its token is cancelled. The steps that did not start have the result
/// [`StepError::Cancelled`].
pub async fn evaluate_document_observed<P: LlmProvider>(
    doc: &Document,
    provider: &P,
    language: ReportLanguage,
    base_delay: Duration,
    observer: &Observer<'_>,
) -> EvaluationRun {
    run_steps(
        doc,
        provider,
        language,
        base_delay,
        None,
        &Step::ALL,
        observer,
    )
    .await
}

/// Runs again only the steps in `again`, keeping the results of the others from `previous`.
/// The Consistency step is rerun only when it is listed, and then reads the current results.
pub async fn retry_steps<P: LlmProvider>(
    doc: &Document,
    provider: &P,
    language: ReportLanguage,
    previous: EvaluationRun,
    again: &[Step],
) -> EvaluationRun {
    retry_steps_with_delay(doc, provider, language, previous, again, BASE_DELAY).await
}

/// Like [`retry_steps`] with a custom first pause between tries.
pub async fn retry_steps_with_delay<P: LlmProvider>(
    doc: &Document,
    provider: &P,
    language: ReportLanguage,
    previous: EvaluationRun,
    again: &[Step],
    base_delay: Duration,
) -> EvaluationRun {
    retry_steps_observed(
        doc,
        provider,
        language,
        previous,
        again,
        base_delay,
        &Observer::silent(),
    )
    .await
}

/// Like [`retry_steps_with_delay`], reporting each rerun step to `observer`.
pub async fn retry_steps_observed<P: LlmProvider>(
    doc: &Document,
    provider: &P,
    language: ReportLanguage,
    previous: EvaluationRun,
    again: &[Step],
    base_delay: Duration,
    observer: &Observer<'_>,
) -> EvaluationRun {
    run_steps(
        doc,
        provider,
        language,
        base_delay,
        Some(previous),
        again,
        observer,
    )
    .await
}

async fn run_steps<P: LlmProvider>(
    doc: &Document,
    provider: &P,
    language: ReportLanguage,
    base_delay: Duration,
    previous: Option<EvaluationRun>,
    only: &[Step],
    observer: &Observer<'_>,
) -> EvaluationRun {
    let report = |step: Step, status: StepStatus| (observer.progress)(Progress { step, status });
    let kept = |step: Step| {
        (!only.contains(&step))
            .then(|| {
                previous
                    .as_ref()
                    .and_then(|run| run.steps.iter().find(|(s, _)| *s == step))
            })
            .flatten()
    };
    // Every step that will run is announced before the first one starts.
    for step in Step::ALL {
        if kept(step).is_none() {
            report(step, StepStatus::Pending);
        }
    }
    let metrics = compute_metrics(doc);
    let mut steps: Vec<(Step, Result<StepResult, StepError>)> = Vec::new();
    // Set when the provider rejects the key during this run: no further call is made with it.
    let mut key_rejected = false;

    for step in Step::ALL {
        if let Some(earlier) = kept(step) {
            steps.push(earlier.clone());
            continue;
        }
        let payload = match step.section_kind() {
            Some(kind) => match doc.section(kind) {
                SectionPresence::Found(section) if !section.text.trim().is_empty() => Some(json!({
                    "step": step.key(),
                    "report_language": language.code(),
                    "document_language_hint": "unknown",
                    "section_title": section.title,
                    "section_text": section.text,
                    "metrics": metrics_json(&metrics),
                })),
                // A heading with nothing under it has nothing to judge.
                _ => None,
            },
            None => {
                let previous_steps: Vec<_> = steps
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
                (!previous_steps.is_empty()).then(|| {
                    json!({
                        "step": step.key(),
                        "report_language": language.code(),
                        "document_language_hint": "unknown",
                        "previous_steps": previous_steps,
                        "metrics": metrics_json(&metrics),
                    })
                })
            }
        };
        // Only a step that had something to send is cancelled; a missing section stays missing.
        if payload.is_some() && observer.cancel.is_cancelled() {
            report(step, StepStatus::Cancelled);
            steps.push((step, Err(StepError::Cancelled)));
            continue;
        }
        let outcome = match payload {
            None => Err(StepError::NotFound),
            Some(_) if key_rejected => Err(StepError::Llm(LlmError::Unauthorized)),
            Some(payload) => {
                report(step, StepStatus::Running);
                run_step(provider, step, language, &payload, base_delay).await
            }
        };
        report(
            step,
            match &outcome {
                Ok(_) | Err(StepError::NotFound) => StepStatus::Done,
                Err(_) => StepStatus::Failed,
            },
        );
        if outcome == Err(StepError::Llm(LlmError::Unauthorized)) {
            key_rejected = true;
        }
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

/// The instructions for `step`: its versioned prompt with the trusted values filled in, and the
/// configured language stated once more at the end so it is the last thing the model reads.
pub fn system_prompt(step: Step, language: ReportLanguage) -> String {
    let body = load_prompt(step)
        .body
        .replace("{report_language}", language.code())
        .replace("{document_language_hint}", "unknown");
    format!(
        "{body}

Write the justification and recommendations in {}.",
        language.name()
    )
}

/// Sends one step. The instructions carry only trusted values (the language); everything that
/// comes from the document travels inside the JSON payload of the user message, so it cannot
/// add to the instructions.
async fn run_step<P: LlmProvider>(
    provider: &P,
    step: Step,
    language: ReportLanguage,
    payload: &serde_json::Value,
    base_delay: Duration,
) -> Result<StepResult, StepError> {
    let system = system_prompt(step, language);
    let request = CompletionRequest {
        system,
        user: payload.to_string(),
    };
    with_retries_after(ATTEMPTS, base_delay, || async {
        let answer = provider.complete(&request).await.map_err(StepError::Llm)?;
        StepResult::parse(&answer).map_err(StepError::Schema)
    })
    .await
}
