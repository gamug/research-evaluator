//! Settings commands: validating the DeepSeek API key.

use crate::llm::{DeepSeekProvider, LlmProvider, DEEPSEEK_BASE_URL};

/// Trims the pasted key and asks `provider` whether it accepts it. The error is a reason that is
/// safe to show: it never contains the key.
pub async fn validate_with<P: LlmProvider>(provider: &P, key: &str) -> Result<(), String> {
    provider
        .validate_key(key.trim())
        .await
        .map_err(|error| error.to_string())
}

/// Validates the key against DeepSeek. The key is not stored here (see WI-008).
#[tauri::command]
pub async fn validate_api_key(key: String) -> Result<(), String> {
    let provider = DeepSeekProvider::new(DEEPSEEK_BASE_URL.to_owned());
    validate_with(&provider, &key).await
}
