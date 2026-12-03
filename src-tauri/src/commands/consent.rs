//! First-run consent: the user must accept that document text is sent to DeepSeek before any
//! evaluation. The decision is stored in the settings database.

use tauri::State;

use crate::config::store::Store;

const CONSENT_KEY: &str = "consent_accepted";
const ACCEPTED: &str = "true";

/// Whether the user has accepted the notice. Anything other than the exact accepted value, and
/// any read failure, counts as not accepted: evaluation stays blocked.
pub fn consent_accepted_with(store: &Store) -> bool {
    matches!(store.get(CONSENT_KEY), Ok(Some(value)) if value == ACCEPTED)
}

/// Records the acceptance.
pub fn accept_consent_with(store: &Store) -> Result<(), String> {
    store
        .set(CONSENT_KEY, ACCEPTED)
        .map_err(|error| error.to_string())
}

#[tauri::command]
pub fn consent_accepted(store: State<'_, Store>) -> bool {
    consent_accepted_with(&store)
}

#[tauri::command]
pub fn accept_consent(store: State<'_, Store>) -> Result<(), String> {
    accept_consent_with(&store)
}
