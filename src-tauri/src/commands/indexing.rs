//! The application side of background indexing (FR-028): where the embedding model is, and how
//! a change of index state reaches the window as the `index-state` event.

use std::path::PathBuf;

use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager, State};

use crate::config::index_worker::{IndexObserver, IndexWorker};
use crate::config::revision_text::{project_index_states, IndexState};
use crate::config::store::Store;

/// The event the window listens to for the progress of an index.
pub const INDEX_EVENT: &str = "index-state";

/// The folder of the model inside the installed application and inside the source tree.
const MODEL_SUBFOLDER: &str = "models/multilingual-e5-small";

/// What the window is told when the index of a revision changes.
#[derive(Debug, Clone, Serialize)]
pub struct IndexEvent {
    pub revision_id: i64,
    pub state: IndexState,
    pub error: Option<String>,
}

/// Sends each change to the window. A change that cannot be delivered is dropped: indexing does
/// not depend on anyone listening, and the state is in the database for the next read.
pub struct TauriObserver {
    app: AppHandle,
}

impl TauriObserver {
    pub fn new(app: AppHandle) -> Self {
        Self { app }
    }
}

impl IndexObserver for TauriObserver {
    fn changed(&self, revision_id: i64, state: IndexState, error: Option<&str>) {
        let _ = self.app.emit(
            INDEX_EVENT,
            IndexEvent {
                revision_id,
                state,
                error: error.map(str::to_owned),
            },
        );
    }
}

/// Where the embedding model files are: next to the installed program, or, when running from the
/// source tree, in `src-tauri/resources/models` where `scripts/fetch-model.mjs` puts them.
pub fn model_folder(app: &AppHandle) -> PathBuf {
    let installed = app
        .path()
        .resource_dir()
        .map(|folder| folder.join(MODEL_SUBFOLDER))
        .unwrap_or_else(|_| PathBuf::from(MODEL_SUBFOLDER));
    if installed.is_dir() || !cfg!(debug_assertions) {
        return installed;
    }
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("resources")
        .join(MODEL_SUBFOLDER)
}

/// The index state of one revision, for the revision list.
#[derive(Debug, Clone, Serialize)]
pub struct RevisionIndex {
    pub revision_id: i64,
    pub state: IndexState,
    pub error: Option<String>,
}

/// The index state of every revision of a project; no project means the Unfiled revisions.
#[tauri::command]
pub fn project_index_state(
    store: State<'_, Store>,
    project_id: Option<i64>,
) -> Result<Vec<RevisionIndex>, String> {
    Ok(project_index_states(&store, project_id)?
        .into_iter()
        .map(|(revision_id, record)| RevisionIndex {
            revision_id,
            state: record.state,
            error: record.error,
        })
        .collect())
}

/// Indexes a failed revision again, from the text the application still holds.
#[tauri::command]
pub fn retry_index(worker: State<'_, IndexWorker>, revision_id: i64) -> Result<(), String> {
    worker.retry(revision_id)
}
