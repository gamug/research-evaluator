//! Bounded retries for one step. Only failures that can pass on their own are tried again:
//! timeouts and unreachable provider, rate limits, server errors and an answer in the wrong
//! format. A rejected key, a missing section or any other error ends the step at once.

use std::fmt;
use std::future::Future;
use std::time::Duration;

use tokio::time::sleep;

use super::schema::SchemaError;
use crate::llm::LlmError;

/// How many times a step is tried in all.
pub const ATTEMPTS: u32 = 3;

/// The pause after the first failed try; it doubles after each one.
pub const BASE_DELAY: Duration = Duration::from_millis(500);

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
    /// The run was cancelled before this step started. Retrying the step runs it.
    Cancelled,
}

impl fmt::Display for StepError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotFound => write!(f, "Not found"),
            Self::Llm(error) => write!(f, "{error}"),
            Self::Schema(error) => write!(f, "{error}"),
            Self::Cancelled => write!(f, "Cancelled"),
        }
    }
}

impl std::error::Error for StepError {}

impl StepError {
    /// Whether trying again can help.
    pub fn is_retryable(&self) -> bool {
        match self {
            Self::Llm(LlmError::Unreachable | LlmError::RateLimited | LlmError::Server(_)) => true,
            Self::Schema(_) => true,
            Self::Llm(LlmError::Unauthorized | LlmError::Other(_))
            | Self::NotFound
            | Self::Cancelled => false,
        }
    }
}

/// Runs `op` up to `max_attempts` times (at least once), pausing 500 ms, then 1 s, between the
/// tries. Returns the first success, or the last error.
pub async fn with_retries<T, F, Fut>(max_attempts: u32, op: F) -> Result<T, StepError>
where
    F: FnMut() -> Fut,
    Fut: Future<Output = Result<T, StepError>>,
{
    with_retries_after(max_attempts, BASE_DELAY, op).await
}

/// Like [`with_retries`] with a custom first pause. There is no pause after the last try.
pub async fn with_retries_after<T, F, Fut>(
    max_attempts: u32,
    base_delay: Duration,
    mut op: F,
) -> Result<T, StepError>
where
    F: FnMut() -> Fut,
    Fut: Future<Output = Result<T, StepError>>,
{
    let max_attempts = max_attempts.max(1);
    let mut attempt = 1;
    loop {
        match op().await {
            Ok(value) => return Ok(value),
            Err(error) if attempt < max_attempts && error.is_retryable() => {
                sleep(base_delay * 2u32.pow(attempt - 1)).await;
                attempt += 1;
            }
            Err(error) => return Err(error),
        }
    }
}
