//! Settings commands: validating, saving and checking the DeepSeek API key. No command ever
//! returns the key.

use crate::config::secrets::{os_store, SecretBackend, SecretStore};
use crate::llm::{DeepSeekProvider, LlmError, LlmProvider, DEEPSEEK_BASE_URL};

/// Trims the pasted key and asks `provider` whether it accepts it. The error is a reason that is
/// safe to show: it never contains the key.
pub async fn validate_with<P: LlmProvider>(provider: &P, key: &str) -> Result<(), String> {
    provider
        .validate_key(key.trim())
        .await
        .map_err(|error| error.to_string())
}

/// Validates the key and only then stores the trimmed key. An invalid key is never stored.
pub async fn save_with<P: LlmProvider, B: SecretBackend>(
    provider: &P,
    store: &SecretStore<B>,
    key: &str,
) -> Result<(), String> {
    validate_with(provider, key).await?;
    store
        .save_api_key(key.trim())
        .map_err(|error| error.to_string())
}

/// Whether a key is stored. Any failure to read the store counts as no key.
pub fn has_key_with<B: SecretBackend>(store: &SecretStore<B>) -> bool {
    matches!(store.load_api_key(), Ok(Some(_)))
}

/// Asks the provider whether the stored key still works. A rejected key asks the user to enter
/// it again.
pub async fn check_stored_with<P: LlmProvider, B: SecretBackend>(
    provider: &P,
    store: &SecretStore<B>,
) -> Result<(), String> {
    let key = match store.load_api_key() {
        Ok(Some(key)) => key,
        Ok(None) => return Err("No API key is saved.".to_owned()),
        Err(error) => return Err(error.to_string()),
    };
    provider
        .validate_key(&key)
        .await
        .map_err(|error| match error {
            LlmError::Unauthorized => {
                "The saved API key was rejected by DeepSeek. Enter it again.".to_owned()
            }
            other => other.to_string(),
        })
}

fn provider() -> DeepSeekProvider {
    DeepSeekProvider::new(DEEPSEEK_BASE_URL.to_owned())
}

/// Validates the key against DeepSeek without storing it.
#[tauri::command]
pub async fn validate_api_key(key: String) -> Result<(), String> {
    validate_with(&provider(), &key).await
}

/// Validates the key, then stores it in the Windows Credential Manager.
#[tauri::command]
pub async fn save_api_key(key: String) -> Result<(), String> {
    let store = os_store().map_err(|error| error.to_string())?;
    save_with(&provider(), &store, &key).await
}

/// Tells the frontend whether a key is stored, never the key itself.
#[tauri::command]
pub fn has_api_key() -> bool {
    os_store().is_ok_and(|store| has_key_with(&store))
}

/// Checks that the stored key is still accepted by DeepSeek.
#[tauri::command]
pub async fn check_stored_api_key() -> Result<(), String> {
    let store = os_store().map_err(|error| error.to_string())?;
    check_stored_with(&provider(), &store).await
}
