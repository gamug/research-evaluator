//! The project manager commands (FR-019). The rules live in `config::projects`.

use tauri::State;

use crate::config::projects::{self, ProjectSummary};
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
