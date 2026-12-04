//! The project manager commands (FR-019). The rules live in `config::projects`.

use tauri::State;

use crate::config::compare::{self, Comparison};
use crate::config::index_worker::IndexWorker;
use crate::config::indexing::add_text_from_file;
use crate::config::projects::{self, ProjectSummary, TimelinePoint};
use crate::config::store::Store;

/// Creates a project and returns its id.
#[tauri::command]
pub fn create_project(store: State<'_, Store>, name: String) -> Result<i64, String> {
    projects::create_project(&store, &name)
}

/// The projects with their revision count, last date and latest overall score.
#[tauri::command]
pub fn list_projects(store: State<'_, Store>) -> Result<Vec<ProjectSummary>, String> {
    projects::list_projects(&store)
}

/// Renames a project; its revisions stay with it.
#[tauri::command]
pub fn rename_project(store: State<'_, Store>, id: i64, name: String) -> Result<(), String> {
    projects::rename_project(&store, id, &name)
}

/// Deletes a project and all its revisions.
#[tauri::command]
pub fn delete_project(store: State<'_, Store>, id: i64) -> Result<(), String> {
    projects::delete_project(&store, id)
}

/// The revisions of a project, oldest first, for the timeline.
#[tauri::command]
pub fn project_timeline(
    store: State<'_, Store>,
    project_id: i64,
) -> Result<Vec<TimelinePoint>, String> {
    projects::project_timeline(&store, project_id)
}

/// The stored report of one revision.
#[tauri::command]
pub fn get_revision(
    store: State<'_, Store>,
    revision_id: i64,
) -> Result<serde_json::Value, String> {
    projects::get_revision(&store, revision_id)
}

/// Compares two stored revisions locally: score, step, metric and section changes, `b - a`.
#[tauri::command]
pub fn compare_revisions(store: State<'_, Store>, a: i64, b: i64) -> Result<Comparison, String> {
    compare::compare_revisions(&store, a, b)
}

/// Deletes one revision of a project.
#[tauri::command]
pub fn delete_revision(store: State<'_, Store>, revision_id: i64) -> Result<(), String> {
    projects::delete_revision(&store, revision_id)
}

/// Clones a project with all its revisions under a new name; returns the new project's id.
#[tauri::command]
pub fn clone_project(
    store: State<'_, Store>,
    source_id: i64,
    new_name: String,
) -> Result<i64, String> {
    projects::clone_project(&store, source_id, &new_name)
}

/// Adds the text of an older revision from the file it was made from, and indexes it in the
/// background. Refuses a file that is not the one the revision was made from.
#[tauri::command]
pub async fn index_revision_from_file(
    store: State<'_, Store>,
    worker: State<'_, IndexWorker>,
    revision_id: i64,
    path: String,
) -> Result<(), String> {
    // Reading a long file must not freeze the window, so it runs off the main thread.
    let store = store.inner().clone();
    let handle = worker.handle();
    tauri::async_runtime::spawn_blocking(move || {
        add_text_from_file(&store, &handle, revision_id, std::path::Path::new(&path))
    })
    .await
    .map_err(|error| error.to_string())?
}
