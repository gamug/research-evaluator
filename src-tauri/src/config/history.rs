//! Saving evaluations locally, only when the user has turned persistence on (FR-015). What is
//! saved is the scores, the justifications, the recommendations and the metrics. The verbatim
//! quotes taken from the document (`evidence`) are removed first, so no document text is written
//! to the database.

use super::store::{Store, StoreError};
use crate::skill::run::RunReport;

const PERSIST_KEY: &str = "persist_evaluations";
const ON: &str = "true";

/// Whether evaluations are saved. Off unless the saved value is exactly `true`; a read failure
/// also counts as off.
pub fn persist_evaluations_with(store: &Store) -> bool {
    matches!(store.get(PERSIST_KEY), Ok(Some(value)) if value == ON)
}

/// Turns saving on or off.
pub fn set_persist_evaluations_with(store: &Store, enabled: bool) -> Result<(), StoreError> {
    store.set(PERSIST_KEY, if enabled { ON } else { "false" })
}

/// Saves `report` and returns its id. This always writes: the setting is checked by
/// [`save_if_enabled`].
pub fn save_evaluation(
    store: &Store,
    file_name: Option<&str>,
    report: &RunReport,
) -> Result<i64, StoreError> {
    let mut stored = report.clone();
    for step in &mut stored.steps {
        if let Some(result) = &mut step.result {
            result.evidence.clear();
        }
    }
    let payload = serde_json::to_string(&stored)
        .map_err(|error| StoreError::from_message(error.to_string()))?;
    store.insert_evaluation(
        file_name,
        &stored.language,
        stored.overall.map(f64::from),
        &payload,
    )
}

/// Saves `report` when persistence is on and the evaluation is complete (it has an overall
/// score). Returns the id, or `None` when nothing was saved.
pub fn save_if_enabled(
    store: &Store,
    file_name: Option<&str>,
    report: &RunReport,
) -> Result<Option<i64>, StoreError> {
    if !persist_evaluations_with(store) || report.overall.is_none() {
        return Ok(None);
    }
    save_evaluation(store, file_name, report).map(Some)
}
