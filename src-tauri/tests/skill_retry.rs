//! Bounded retries with exponential backoff: only failures that can pass on their own are
//! retried, and time is paused so the tests do not wait.

use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::Mutex;
use std::time::Duration;

use research_evaluator_lib::llm::{CompletionRequest, LlmError, LlmProvider};
use research_evaluator_lib::skill::retry::{with_retries, with_retries_after, StepError};
use research_evaluator_lib::skill::schema::StepResult;
use tokio::time::Instant;

const GOOD: &str = r#"{"score":4,"justification":"ok","evidence":["q"],"recommendations":["r"]}"#;

/// Answers from a script, one entry per call; the last entry repeats.
struct Scripted {
    answers: Mutex<Vec<Result<String, LlmError>>>,
    calls: AtomicU32,
}

impl Scripted {
    fn new(answers: Vec<Result<String, LlmError>>) -> Self {
        Self {
            answers: Mutex::new(answers),
            calls: AtomicU32::new(0),
        }
    }
    fn calls(&self) -> u32 {
        self.calls.load(Ordering::SeqCst)
    }
}

impl LlmProvider for Scripted {
    async fn validate_key(&self, _key: &str) -> Result<(), LlmError> {
        Ok(())
    }
    async fn complete(&self, _request: &CompletionRequest) -> Result<String, LlmError> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        let mut answers = self.answers.lock().unwrap();
        if answers.len() > 1 {
            answers.remove(0)
        } else {
            answers[0].clone()
        }
    }
}

async fn attempt(provider: &Scripted) -> Result<StepResult, StepError> {
    let request = CompletionRequest {
        system: String::new(),
        user: String::new(),
    };
    let answer = provider.complete(&request).await.map_err(StepError::Llm)?;
    StepResult::parse(&answer).map_err(StepError::Schema)
}

#[tokio::test(start_paused = true)]
async fn transient_500_is_retried_then_succeeds() {
    let provider = Scripted::new(vec![
        Err(LlmError::Server(500)),
        Err(LlmError::RateLimited),
        Ok(GOOD.to_owned()),
    ]);
    let result = with_retries(3, || attempt(&provider)).await;
    assert_eq!(result.unwrap().score, 4.0);
    assert_eq!(provider.calls(), 3);
}

#[tokio::test(start_paused = true)]
async fn malformed_json_is_retried_then_fails_the_step() {
    let provider = Scripted::new(vec![Ok("not json".to_owned())]);
    let result = with_retries(3, || attempt(&provider)).await;
    assert!(matches!(result, Err(StepError::Schema(_))));
    assert_eq!(provider.calls(), 3);
}

#[tokio::test(start_paused = true)]
async fn unauthorized_is_not_retried() {
    let provider = Scripted::new(vec![Err(LlmError::Unauthorized)]);
    let result = with_retries(3, || attempt(&provider)).await;
    assert_eq!(result, Err(StepError::Llm(LlmError::Unauthorized)));
    assert_eq!(provider.calls(), 1);
}

#[tokio::test(start_paused = true)]
async fn timeouts_are_retried_and_other_errors_are_not() {
    let provider = Scripted::new(vec![Err(LlmError::Unreachable), Ok(GOOD.to_owned())]);
    assert!(with_retries(3, || attempt(&provider)).await.is_ok());
    assert_eq!(provider.calls(), 2);

    let provider = Scripted::new(vec![Err(LlmError::Other("bad request".to_owned()))]);
    assert!(with_retries(3, || attempt(&provider)).await.is_err());
    assert_eq!(provider.calls(), 1);
}

#[tokio::test(start_paused = true)]
async fn a_missing_section_is_not_retried() {
    let calls = AtomicU32::new(0);
    let result: Result<(), StepError> = with_retries(3, || {
        calls.fetch_add(1, Ordering::SeqCst);
        async { Err(StepError::NotFound) }
    })
    .await;
    assert_eq!(result, Err(StepError::NotFound));
    assert_eq!(calls.load(Ordering::SeqCst), 1);
}

#[tokio::test(start_paused = true)]
async fn the_delay_doubles_between_attempts_and_there_is_none_after_the_last() {
    let provider = Scripted::new(vec![Err(LlmError::Server(503))]);
    let start = Instant::now();
    let result = with_retries_after(3, Duration::from_millis(100), || attempt(&provider)).await;
    assert_eq!(result, Err(StepError::Llm(LlmError::Server(503))));
    // 100 ms after the first attempt, 200 ms after the second, nothing after the third.
    assert_eq!(start.elapsed(), Duration::from_millis(300));
}

#[tokio::test(start_paused = true)]
async fn the_number_of_attempts_is_bounded_and_at_least_one() {
    let provider = Scripted::new(vec![Err(LlmError::RateLimited)]);
    let _ = with_retries(5, || attempt(&provider)).await;
    assert_eq!(provider.calls(), 5);
    let provider = Scripted::new(vec![Err(LlmError::RateLimited)]);
    let _ = with_retries(0, || attempt(&provider)).await;
    assert_eq!(provider.calls(), 1);
}
