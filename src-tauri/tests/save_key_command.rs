//! Saving the key validates it first, stores only the trimmed key, and never returns it.

use std::sync::Mutex;

use research_evaluator_lib::commands::settings::{check_stored_with, has_key_with, save_with};
use research_evaluator_lib::config::secrets::{MemoryBackend, SecretStore};
use research_evaluator_lib::llm::{CompletionRequest, LlmError, LlmProvider};

struct FakeProvider {
    answer: Result<(), LlmError>,
    calls: Mutex<usize>,
}

impl FakeProvider {
    fn answering(answer: Result<(), LlmError>) -> Self {
        Self {
            answer,
            calls: Mutex::new(0),
        }
    }
}

impl LlmProvider for FakeProvider {
    async fn complete(&self, _request: &CompletionRequest) -> Result<String, LlmError> {
        Err(LlmError::Other("not used by this test".to_owned()))
    }

    async fn validate_key(&self, _key: &str) -> Result<(), LlmError> {
        *self.calls.lock().unwrap() += 1;
        self.answer.clone()
    }
}

fn empty_store() -> SecretStore<MemoryBackend> {
    SecretStore::new(MemoryBackend::default())
}

#[tokio::test]
async fn save_requires_validation_first() {
    let provider = FakeProvider::answering(Err(LlmError::Unauthorized));
    let store = empty_store();
    let reason = save_with(&provider, &store, "sk-bad").await.unwrap_err();
    assert!(reason.contains("rejected"), "got {reason}");
    assert_eq!(
        store.load_api_key(),
        Ok(None),
        "an invalid key is not stored"
    );
}

#[tokio::test]
async fn save_stores_the_trimmed_key_after_validation() {
    let provider = FakeProvider::answering(Ok(()));
    let store = empty_store();
    save_with(&provider, &store, "  sk-test\r\n").await.unwrap();
    assert_eq!(store.load_api_key(), Ok(Some("sk-test".to_owned())));
    assert_eq!(*provider.calls.lock().unwrap(), 1);
}

#[tokio::test]
async fn save_reports_a_store_failure_without_the_key() {
    let provider = FakeProvider::answering(Ok(()));
    let store = empty_store();
    // A key with an inner space passes the provider fake but not the store.
    let reason = save_with(&provider, &store, "sk te st").await.unwrap_err();
    assert!(!reason.contains("sk te st"), "got {reason}");
    assert_eq!(store.load_api_key(), Ok(None));
}

#[test]
fn has_api_key_returns_only_a_boolean() {
    let store = empty_store();
    assert!(!has_key_with(&store));
    store.save_api_key("sk-test").unwrap();
    let has: bool = has_key_with(&store);
    assert!(has);
}

#[tokio::test]
async fn stored_key_rejected_by_deepseek_prompts_to_re_enter_it() {
    let provider = FakeProvider::answering(Err(LlmError::Unauthorized));
    let store = empty_store();
    store.save_api_key("sk-old").unwrap();
    let message = check_stored_with(&provider, &store).await.unwrap_err();
    assert!(message.contains("Enter it again"), "got {message}");
    assert!(!message.contains("sk-old"));
}

#[tokio::test]
async fn checking_without_a_stored_key_says_so() {
    let provider = FakeProvider::answering(Ok(()));
    let message = check_stored_with(&provider, &empty_store())
        .await
        .unwrap_err();
    assert!(message.contains("No API key"), "got {message}");
    assert_eq!(*provider.calls.lock().unwrap(), 0);
}

#[tokio::test]
async fn a_stored_key_that_deepseek_accepts_passes_the_check() {
    let provider = FakeProvider::answering(Ok(()));
    let store = empty_store();
    store.save_api_key("sk-test").unwrap();
    assert_eq!(check_stored_with(&provider, &store).await, Ok(()));
}

/// True when `text` uses `name` as a macro or path on its own, not inside a longer identifier
/// such as `dialog::` or `eprintln!` when looking for `println!`.
fn uses_macro(text: &str, name: &str) -> bool {
    text.match_indices(name).any(|(at, _)| {
        text[..at]
            .chars()
            .next_back()
            .is_none_or(|before| !(before.is_alphanumeric() || before == '_'))
    })
}

#[test]
fn uses_macro_ignores_longer_identifiers() {
    assert!(uses_macro("println!(\"x\")", "println!"));
    assert!(uses_macro("    log::info!(\"x\")", "log::"));
    assert!(!uses_macro("eprintln!(\"x\")", "println!"));
    assert!(!uses_macro("let _ = dialog::open();", "log::"));
    assert!(!uses_macro("catalog::load()", "log::"));
}

/// The key must never reach a log. The application has no logging yet, so this guards the
/// cheapest leak: a print or debug macro in the backend sources.
#[test]
fn key_never_appears_in_log_output() {
    let src = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut stack = vec![src];
    while let Some(dir) = stack.pop() {
        for entry in std::fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                stack.push(path);
            } else if path.extension().is_some_and(|e| e == "rs") {
                let text = std::fs::read_to_string(&path).unwrap();
                for forbidden in [
                    "println!",
                    "eprintln!",
                    "print!(",
                    "dbg!",
                    "tracing::",
                    "log::",
                ] {
                    assert!(
                        !uses_macro(&text, forbidden),
                        "{} uses {forbidden}: add a logging policy that redacts the key first",
                        path.display()
                    );
                }
            }
        }
    }
}
