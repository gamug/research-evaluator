//! The project manager commands (FR-019). The rules live in `config::projects`.

use std::sync::Arc;
use std::time::Duration;

use tauri::State;

use crate::commands::evaluation::{evaluation_provider, require_consent};
use crate::config::compare::{self, Comparison};
use crate::config::index_worker::IndexWorker;
use crate::config::indexing::add_text_from_file;
use crate::config::projects::{self, ProjectSummary, TimelinePoint};
use crate::config::rag::{
    answer_question, check_question, retrieve, Answer, AskLock, QueryEmbedder, ASK_EXCERPTS,
};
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

/// Answers a question about a revision from the excerpts of it that bear on the question, after
/// the person has confirmed that they will be sent to DeepSeek. A question with no relevant
/// excerpt is answered here with no call, and needs no confirmation.
#[tauri::command]
pub async fn ask_revision(
    store: State<'_, Store>,
    embedder: State<'_, Arc<QueryEmbedder>>,
    lock: State<'_, AskLock>,
    revision_id: i64,
    question: String,
    confirmed: bool,
) -> Result<Answer, String> {
    require_consent(&store)?;
    check_question(&question)?;
    // Loading the model and embedding the question must not freeze the window.
    let (store, embedder, asked) = (
        store.inner().clone(),
        Arc::clone(&embedder),
        question.clone(),
    );
    let excerpts = tauri::async_runtime::spawn_blocking(move || {
        let model = embedder.get().map_err(|error| error.to_string())?;
        retrieve(&store, model.as_ref(), revision_id, &asked, ASK_EXCERPTS)
    })
    .await
    .map_err(|error| error.to_string())??;
    // One question per revision at a time, from the moment something is about to be sent.
    let _guard = if confirmed && !excerpts.is_empty() {
        Some(
            lock.acquire(revision_id)
                .ok_or("A question about this revision is already being answered.")?,
        )
    } else {
        None
    };
    answer_question(
        &evaluation_provider(),
        &question,
        &excerpts,
        confirmed,
        Duration::from_secs(2),
    )
    .await
}
