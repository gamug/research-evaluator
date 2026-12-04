//! Saving evaluations locally, only when the user has turned persistence on (FR-015). What is
//! saved is the scores, the justifications, the recommendations and the metrics. The verbatim
//! quotes taken from the document (`evidence`) are removed first, so no document text is written
//! to the database.

use super::store::{NewRevision, Store, StoreError};
use crate::parser::fingerprint::fingerprint;
use crate::parser::model::Document;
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

/// The report as stored: the verbatim quotes taken from the document are removed, so no
/// document text is written to the database (adr-014).
fn stored_payload(report: &RunReport) -> Result<(RunReport, String), StoreError> {
    let mut stored = report.clone();
    for step in &mut stored.steps {
        if let Some(result) = &mut step.result {
            result.evidence.clear();
        }
    }
    let payload = serde_json::to_string(&stored)
        .map_err(|error| StoreError::from_message(error.to_string()))?;
    Ok((stored, payload))
}

/// Saves `report` and returns its id. This always writes: the setting is checked by
/// [`save_if_enabled`].
pub fn save_evaluation(
    store: &Store,
    file_name: Option<&str>,
    report: &RunReport,
) -> Result<i64, StoreError> {
    let (stored, payload) = stored_payload(report)?;
    store.insert_evaluation(
        file_name,
        &stored.language,
        stored.overall.map(f64::from),
        &payload,
    )
}

/// Adds `report` to a project as a new revision, whatever the persistence setting is (FR-020).
/// The revision keeps the fingerprints of `document`, never its text.
pub fn save_revision(
    store: &Store,
    project_id: Option<i64>,
    label: Option<&str>,
    document: &Document,
    report: &RunReport,
) -> Result<i64, StoreError> {
    let (stored, payload) = stored_payload(report)?;
    let print = fingerprint(document);
    let section_hashes = serde_json::to_string(&print.sections)
        .map_err(|error| StoreError::from_message(error.to_string()))?;
    let label = label.map(str::trim).filter(|l| !l.is_empty());
    store.insert_revision(&NewRevision {
        project_id,
        label,
        file_name: document.name.as_deref(),
        content_hash: &print.whole,
        section_hashes: &section_hashes,
        overall: stored.overall.map(f64::from),
        payload: &payload,
    })
}

/// Replaces the result of a revision after a retried step, instead of adding another revision.
pub fn update_revision(
    store: &Store,
    revision_id: i64,
    report: &RunReport,
) -> Result<(), StoreError> {
    let (stored, payload) = stored_payload(report)?;
    store.update_revision_result(revision_id, stored.overall.map(f64::from), &payload)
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
