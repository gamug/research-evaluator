//! Asks the model which lines of a document are section headings (FR-036, adr-022). Only the
//! numbered opening of each line is sent and only line numbers and kinds come back, so the text
//! that is evaluated stays the author's.

use std::collections::BTreeMap;
use std::time::Duration;

use serde::Deserialize;

use super::cost::{estimate_calls, CONTEXT_LIMIT_TOKENS};
use super::retry::{with_retries_after, StepError};
use super::schema::{split_version, SchemaError};
use crate::llm::{CompletionRequest, LlmProvider};
use crate::parser::model::{is_references_heading, SectionKind};
use crate::parser::outline::OutlineEntry;

/// How much of a line is sent: enough to tell whether it looks like a heading.
const LINE_CHARS: usize = 60;

/// The answer is asked for once more when it cannot be used.
const ATTEMPTS: u32 = 2;

const PROMPT: &str = include_str!("../../../skills/research-evaluator/prompts/outline.md");

/// What proposing the headings of a document is expected to cost.
#[derive(Debug, Clone, PartialEq, serde::Serialize)]
pub struct OutlineEstimate {
    pub input_tokens: u64,
    pub usd: f64,
}

/// Where the text to send stops: at the reference list, when its heading is in the second half
/// of the document (an earlier one is an entry of a contents page).
fn sent_end(lines: &[String]) -> usize {
    lines
        .iter()
        .rposition(|line| is_references_heading(line))
        .filter(|at| *at >= lines.len() / 2)
        .unwrap_or(lines.len())
}

fn request(lines: &[String]) -> CompletionRequest {
    let user = lines[..sent_end(lines)]
        .iter()
        .enumerate()
        .filter(|(_, line)| !line.is_empty())
        .map(|(number, line)| {
            let opening: String = line.chars().take(LINE_CHARS).collect();
            format!("{number}| {opening}")
        })
        .collect::<Vec<_>>()
        .join("\n");
    CompletionRequest {
        system: split_version(PROMPT).body,
        user,
    }
}

/// The estimate of the proposal call, or why the document cannot be sent.
pub fn estimate(lines: &[String]) -> Result<OutlineEstimate, String> {
    let request = request(lines);
    let chars = request.system.chars().count() + request.user.chars().count();
    let (input_tokens, _, usd) = estimate_calls(&[chars]);
    if input_tokens > CONTEXT_LIMIT_TOKENS {
        return Err(
            "The document is too long to propose sections for; it is not cut down.".to_owned(),
        );
    }
    Ok(OutlineEstimate { input_tokens, usd })
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Answer {
    headings: Vec<Heading>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Heading {
    line: usize,
    kind: SectionKind,
}

/// The headings of a model answer, each once and in file order. An answer that names a line that
/// was not sent is refused whole.
fn parse(answer: &str, lines: &[String]) -> Result<Vec<OutlineEntry>, SchemaError> {
    // serde's own message can quote the answer, so only the kind of failure is kept.
    let answer: Answer = serde_json::from_str(answer.trim())
        .map_err(|_| SchemaError::Invalid("not the list of headings".to_owned()))?;
    let end = sent_end(lines);
    let mut headings = BTreeMap::new();
    for Heading { line, kind } in answer.headings {
        let title = lines[..end]
            .get(line)
            .filter(|title| !title.is_empty())
            .ok_or_else(|| SchemaError::Invalid("a line that was not sent".to_owned()))?;
        headings.entry(line).or_insert_with(|| OutlineEntry {
            line,
            kind,
            title: title.clone(),
        });
    }
    Ok(headings.into_values().collect())
}

/// Asks `provider` for the headings of `lines`.
pub async fn propose<P: LlmProvider>(
    provider: &P,
    lines: &[String],
    base_delay: Duration,
) -> Result<Vec<OutlineEntry>, StepError> {
    let request = request(lines);
    with_retries_after(ATTEMPTS, base_delay, || async {
        let answer = provider.complete(&request).await.map_err(StepError::Llm)?;
        parse(&answer, lines).map_err(StepError::Schema)
    })
    .await
}
