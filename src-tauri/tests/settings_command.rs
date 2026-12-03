//! The validate command trims the pasted key and turns provider errors into messages.

use std::sync::Mutex;

use research_evaluator_lib::commands::settings::validate_with;
use research_evaluator_lib::llm::{CompletionRequest, LlmError, LlmProvider};

/// A provider that records the key it receives and answers with a canned result.
struct FakeProvider {
    answer: Result<(), LlmError>,
    seen: Mutex<Vec<String>>,
}

impl FakeProvider {
    fn answering(answer: Result<(), LlmError>) -> Self {
        Self {
            answer,
            seen: Mutex::new(Vec::new()),
        }
    }
}

impl LlmProvider for FakeProvider {
    async fn complete(&self, _request: &CompletionRequest) -> Result<String, LlmError> {
        Err(LlmError::Other("not used by this test".to_owned()))
    }

    async fn validate_key(&self, key: &str) -> Result<(), LlmError> {
        self.seen.lock().unwrap().push(key.to_owned());
        self.answer.clone()
    }
}

#[tokio::test]
async fn validate_accepts_a_key_the_provider_accepts() {
    let provider = FakeProvider::answering(Ok(()));
    assert_eq!(validate_with(&provider, "sk-test").await, Ok(()));
}

#[tokio::test]
async fn validate_trims_surrounding_whitespace_before_calling_the_provider() {
    let provider = FakeProvider::answering(Ok(()));
    validate_with(&provider, "  sk-test\r\n").await.unwrap();
    assert_eq!(*provider.seen.lock().unwrap(), vec!["sk-test".to_owned()]);
}

#[tokio::test]
async fn validate_turns_a_rejected_key_into_a_reason() {
    let provider = FakeProvider::answering(Err(LlmError::Unauthorized));
    let reason = validate_with(&provider, "sk-test").await.unwrap_err();
    assert!(reason.contains("rejected"), "got {reason}");
}

#[tokio::test]
async fn validate_turns_an_unreachable_provider_into_a_reason() {
    let provider = FakeProvider::answering(Err(LlmError::Unreachable));
    let reason = validate_with(&provider, "sk-test").await.unwrap_err();
    assert!(reason.contains("reached"), "got {reason}");
}

#[tokio::test]
async fn validate_never_repeats_the_key_in_the_reason() {
    let provider = FakeProvider::answering(Err(LlmError::Other("failed".to_owned())));
    let reason = validate_with(&provider, "sk-secret-value")
        .await
        .unwrap_err();
    assert!(!reason.contains("sk-secret-value"));
}
