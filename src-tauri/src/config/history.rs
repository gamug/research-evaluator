//! Saving evaluations as revisions (FR-020, FR-032, adr-021). What is saved is the scores, the
//! justifications, the recommendations and the metrics. The verbatim quotes taken from the
//! document (`evidence`) are removed first, so no quote is written to the database.

use super::store::{NewRevision, Store, StoreError};
use crate::parser::fingerprint::fingerprint;
use crate::parser::model::Document;
use crate::skill::run::RunReport;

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

/// Adds `report` as a new revision of a project, or of no project (Unfiled) when `project_id` is
/// `None` (FR-020, FR-032).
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
