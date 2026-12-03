//! Exporting the report as a PDF. The report is a page of the app itself, shown in a hidden
//! window with the evaluation data, and printed by WebView2 (adr-005). The PDF is written to a
//! temporary file beside the destination and renamed when it is complete, so a failed export
//! leaves no partial file.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::mpsc;
use std::time::Duration;

use serde::Serialize;
use tauri::{Listener, Manager, State, WebviewUrl, WebviewWindowBuilder};

use super::evaluation::EvaluationSession;
use super::report_name::{
    normalize_report_name, resolve_destination, suggest_report_name as suggest_in,
};
use crate::skill::run::RunReport;

/// The label of the hidden window that shows the report.
const REPORT_WINDOW: &str = "report";
/// The event the report page sends when it has drawn itself.
const READY_EVENT: &str = "report://ready";
const READY_TIMEOUT: Duration = Duration::from_secs(30);

/// What the report page needs.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ReportData {
    pub payload: RunReport,
    /// The name of the evaluated file, without its folder.
    pub file_name: Option<String>,
    /// The service that wrote the assessments, named in the report.
    pub provider: &'static str,
}

/// The data of the evaluation in the session, or the reason there is nothing to export. A run
/// with a failed step has no overall score and is not exported: it would read as a final result.
pub fn report_data_with(session: &EvaluationSession) -> Result<ReportData, String> {
    let Some((document, language, run)) = session.snapshot() else {
        return Err("There is no evaluation to export.".to_owned());
    };
    let payload = run.report(&document, language);
    if payload.overall.is_none() {
        return Err(
            "The evaluation is not complete: retry the failed steps before exporting.".to_owned(),
        );
    }
    Ok(ReportData {
        payload,
        file_name: document.name,
        provider: "DeepSeek",
    })
}

/// Checks the destination, lets `print` write the PDF to a temporary file beside it and moves
/// that file into place. On any failure the temporary file is removed and the destination is
/// left as it was.
pub fn export_with<F>(destination: &Path, print: F) -> Result<(), String>
where
    F: FnOnce(&Path) -> Result<(), String>,
{
    let is_pdf = destination
        .extension()
        .is_some_and(|extension| extension.eq_ignore_ascii_case("pdf"));
    if !is_pdf {
        return Err("Choose a file name that ends in .pdf.".to_owned());
    }
    if destination.is_dir() {
        return Err("The destination is a folder, not a file.".to_owned());
    }
    let folder = match destination.parent() {
        Some(parent) if !parent.as_os_str().is_empty() => parent,
        _ => Path::new("."),
    };
    if !folder.is_dir() {
        return Err(format!("The folder {} does not exist.", folder.display()));
    }
    let mut temporary = destination.as_os_str().to_owned();
    temporary.push(".part");
    let temporary = PathBuf::from(temporary);
    // Creating the file first shows an unwritable folder before any printing is done.
    fs::File::create(&temporary).map_err(|error| {
        format!(
            "The report cannot be saved in {}: {error}",
            folder.display()
        )
    })?;
    let result = print(&temporary).and_then(|()| {
        fs::rename(&temporary, destination)
            .map_err(|error| format!("The report could not be saved: {error}"))
    });
    if result.is_err() {
        let _ = fs::remove_file(&temporary);
    }
    result
}

/// The data of the evaluation to export, for the report page.
#[tauri::command]
pub fn get_report_data(session: State<'_, EvaluationSession>) -> Result<ReportData, String> {
    report_data_with(&session)
}

/// Saves the report of the current evaluation as a PDF named `file_name` in `folder`. The name
/// gets `.pdf` when it lacks it. An existing file is replaced only when `overwrite` is true;
/// otherwise the answer is `The file already exists.` and nothing is written.
#[tauri::command]
pub async fn export_report(
    app: tauri::AppHandle,
    session: State<'_, EvaluationSession>,
    folder: String,
    file_name: String,
    overwrite: bool,
) -> Result<(), String> {
    // Fail before any window is opened when there is nothing to export or the name is refused.
    report_data_with(&session)?;
    let destination = resolve_destination(Path::new(&folder), &file_name, overwrite)?;
    tauri::async_runtime::spawn_blocking(move || print_report(&app, &destination))
        .await
        .map_err(|_| "The export was interrupted.".to_owned())?
}

/// The folder a report is offered in: the user's Documents folder, or the home folder when the
/// system has none.
#[tauri::command]
pub fn default_report_folder(app: tauri::AppHandle) -> Result<String, String> {
    let paths = app.path();
    paths
        .document_dir()
        .or_else(|_| paths.home_dir())
        .map(|folder| folder.to_string_lossy().into_owned())
        .map_err(|_| "No default folder is available; choose one.".to_owned())
}

/// The name as it will be saved (with `.pdf` added when missing), or why it is refused. The
/// interface asks while the user types, so the rules live only in the backend.
#[tauri::command]
pub fn check_report_name(name: String) -> Result<String, String> {
    normalize_report_name(&name)
}

/// A report name for today that is not yet used in `folder`: `report_YYYY_MM_DD.pdf`, then
/// `_2`, `_3`. The date is the user's local date, sent by the interface.
#[tauri::command]
pub fn suggest_report_name(folder: String, year: i32, month: u32, day: u32) -> String {
    suggest_in(Path::new(&folder), year, month, day)
}

fn print_report(app: &tauri::AppHandle, destination: &Path) -> Result<(), String> {
    close_stale_report_window(app);
    export_with(destination, |temporary| {
        let (ready, wait) = mpsc::channel::<()>();
        let listener = app.once(READY_EVENT, move |_| {
            let _ = ready.send(());
        });
        let window = WebviewWindowBuilder::new(
            app,
            REPORT_WINDOW,
            WebviewUrl::App("index.html?report=1".into()),
        )
        .visible(false)
        .inner_size(900.0, 1200.0)
        .build()
        .map_err(|error| format!("The report page could not be opened: {error}"))?;
        let outcome = wait
            .recv_timeout(READY_TIMEOUT)
            .map_err(|_| "The report page did not load.".to_owned())
            .and_then(|()| crate::pdf::print_to_pdf(&window, temporary));
        app.unlisten(listener);
        let _ = window.destroy();
        outcome
    })
}

/// Makes sure a stale window from an interrupted export does not block the next one.
fn close_stale_report_window(app: &tauri::AppHandle) {
    if let Some(window) = app.get_webview_window(REPORT_WINDOW) {
        let _ = window.destroy();
    }
}
