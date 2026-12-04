//! Estimates what an evaluation will cost before any call is made (FR-016). DeepSeek's tokenizer
//! is not available in Rust, so the token count is the character count divided by four with a
//! safety margin added; the interface labels the figure as an estimate.

use serde::Serialize;

use super::schema::load_prompt;
use super::Step;
use crate::parser::model::{Document, SectionPresence};

/// The confirmation cap in US dollars when the user has not set one.
pub const DEFAULT_CAP_USD: f64 = 0.50;

/// Characters per token used for the estimate.
const CHARS_PER_TOKEN: u64 = 4;
/// Added to every token count, because the real tokenizer usually differs from the estimate.
const SAFETY_MARGIN_PERCENT: u64 = 20;
/// The model's context window in tokens (DeepSeek pricing page, checked 2026-12-03).
pub const CONTEXT_LIMIT_TOKENS: u64 = 1_000_000;
/// Dollars per million input tokens, cache miss, peak hours: the highest published rate, so the
/// estimate does not understate the cost (DeepSeek pricing page, checked 2026-12-03).
const INPUT_USD_PER_MILLION: f64 = 0.30;
/// Dollars per million output tokens, peak hours (same source).
const OUTPUT_USD_PER_MILLION: f64 = 1.20;
/// A step answers with a short JSON object; this allows for a long justification.
const OUTPUT_TOKENS_PER_CALL: u64 = 1_000;
/// The metrics object and the other fields that travel with every section.
const PAYLOAD_OVERHEAD_TOKENS: u64 = 300;
/// What the consistency step reads: the earlier steps' scores and justifications.
const CONSISTENCY_INPUT_TOKENS: u64 = 3_000;

/// What an evaluation of a document is expected to cost.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct CostEstimate {
    pub input_tokens: u64,
    pub output_tokens: u64,
    pub usd: f64,
    /// The number of calls the evaluation makes.
    pub calls: usize,
    /// Steps whose input would not fit in the context window. They are reported, not cut down:
    /// the user decides, and the text is never silently truncated.
    pub over_limit: Vec<Step>,
}

impl CostEstimate {
    /// Whether the user must confirm before the evaluation starts: the estimate is above the cap.
    pub fn exceeds(&self, cap_usd: f64) -> bool {
        self.usd > cap_usd
    }
}

/// Estimates the cost of evaluating `doc` with the model's published context limit.
pub fn estimate_cost(doc: &Document) -> CostEstimate {
    estimate_cost_with_limit(doc, CONTEXT_LIMIT_TOKENS)
}

/// As [`estimate_cost`], with an explicit context limit.
pub fn estimate_cost_with_limit(doc: &Document, context_limit: u64) -> CostEstimate {
    let mut input_tokens = 0;
    let mut calls = 0;
    let mut over_limit = Vec::new();

    for step in Step::ALL {
        let body = match step.section_kind() {
            Some(kind) => match doc.section(kind) {
                SectionPresence::Found(section) if !section.text.trim().is_empty() => {
                    tokens(section.text.chars().count() + section.title.chars().count())
                }
                // No call is made for a missing or empty section.
                _ => continue,
            },
            // The consistency step runs only when an earlier step has something to read.
            None if calls == 0 => continue,
            None => CONSISTENCY_INPUT_TOKENS,
        };
        let prompt = tokens(load_prompt(step).body.chars().count());
        let input = with_margin(prompt + body + PAYLOAD_OVERHEAD_TOKENS);
        if input > context_limit {
            over_limit.push(step);
        }
        input_tokens += input;
        calls += 1;
    }

    let output_tokens = with_margin(OUTPUT_TOKENS_PER_CALL * calls as u64);
    let usd = input_tokens as f64 / 1e6 * INPUT_USD_PER_MILLION
        + output_tokens as f64 / 1e6 * OUTPUT_USD_PER_MILLION;
    CostEstimate {
        input_tokens,
        output_tokens,
        usd,
        calls,
        over_limit,
    }
}

pub(crate) fn tokens(chars: usize) -> u64 {
    (chars as u64).div_ceil(CHARS_PER_TOKEN)
}

fn with_margin(tokens: u64) -> u64 {
    (tokens * (100 + SAFETY_MARGIN_PERCENT)).div_ceil(100)
}

/// The expected tokens and cost of calls whose requests are the given numbers of characters (the
/// instructions and the payload together), each answered with a short JSON object. Returns the
/// input tokens, the output tokens and the dollars, with the same margin and rates as
/// [`estimate_cost`].
pub fn estimate_calls(request_chars: &[usize]) -> (u64, u64, f64) {
    let input_tokens: u64 = request_chars
        .iter()
        .map(|chars| with_margin(tokens(*chars) + PAYLOAD_OVERHEAD_TOKENS))
        .sum();
    let output_tokens = with_margin(OUTPUT_TOKENS_PER_CALL * request_chars.len() as u64);
    let usd = input_tokens as f64 / 1e6 * INPUT_USD_PER_MILLION
        + output_tokens as f64 / 1e6 * OUTPUT_USD_PER_MILLION;
    (input_tokens, output_tokens, usd)
}
