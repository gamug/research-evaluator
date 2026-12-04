//! The commands behind the change reports of a comparison (FR-027, adr-020): the estimate, the
//! run that the user confirmed, and the reports already stored. Each report costs one call to
//! DeepSeek, so nothing is sent before the window passes `confirmed`.

use std::time::Duration;

use tauri::{AppHandle, Emitter, State};

use crate::commands::evaluation::{evaluation_provider, report_language_with, require_consent};
use crate::config::change_report::{
    self, ReportEstimate, ReportLock, ReportProgress, SectionReport,
};
use crate::config::store::Store;

/// The event the window listens to while the reports are written.
pub const REPORT_EVENT: &str = "change-report-progress";

const BASE_DELAY: Duration = Duration::from_secs(2);

/// What writing the reports of a comparison would cost. Nothing is sent.
#[tauri::command]
pub fn estimate_change_reports(
    store: State<'_, Store>,
    a: i64,
    b: i64,
) -> Result<ReportEstimate, String> {
    change_report::estimate_change_reports(&store, a, b)
}

/// The reports already stored for a pair of revisions.
#[tauri::command]
pub fn list_change_reports(
    store: State<'_, Store>,
    a: i64,
    b: i64,
) -> Result<Vec<SectionReport>, String> {
    let (older, newer) = change_report::ordered(&store, a, b)?;
    change_report::stored_change_reports(&store, older, newer)
}

/// Writes the reports that are missing, after the user confirmed the estimate.
#[tauri::command]
pub async fn write_change_reports(
    app: AppHandle,
    store: State<'_, Store>,
    lock: State<'_, ReportLock>,
    a: i64,
    b: i64,
    confirmed: bool,
) -> Result<Vec<SectionReport>, String> {
    require_consent(&store)?;
    let language = report_language_with(&store);
    let emit = move |progress: ReportProgress| {
        let _ = app.emit(REPORT_EVENT, progress);
    };
    change_report::write_change_reports(
        &store,
        &evaluation_provider(),
        a,
        b,
        language,
        confirmed,
        BASE_DELAY,
        &emit,
        &lock,
    )
    .await
}
