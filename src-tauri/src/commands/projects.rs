//! The project manager commands (FR-019). The rules live in `config::projects`.

use std::sync::Arc;
use std::time::Duration;

use tauri::State;

use crate::commands::evaluation::{evaluation_provider, require_consent};
use crate::config::chats::first_chat;
use crate::config::compare::{self, Comparison};
use crate::config::index_worker::IndexWorker;
use crate::config::indexing::add_text_from_file;
use crate::config::projects::{self, ProjectSummary, RevisionRow, TimelinePoint};
use crate::config::rag::{
    answer_question, chat_context, chat_history as read_chat, check_question,
    clear_chat_unless_asking, keep_exchange, retrieve_in_context, Answer, AskLock, ChatMessage,
    QueryEmbedder, ASK_EXCERPTS,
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

/// The revisions of a project, oldest first, for the timeline; no project means the Unfiled
/// revisions.
#[tauri::command]
pub fn project_timeline(
    store: State<'_, Store>,
    project_id: Option<i64>,
) -> Result<Vec<TimelinePoint>, String> {
    projects::project_timeline(&store, project_id)
}

/// Every revision of every project and every Unfiled one, newest first, for the sidebar.
#[tauri::command]
pub fn list_revisions(store: State<'_, Store>) -> Result<Vec<RevisionRow>, String> {
    projects::list_revisions(&store)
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

/// Moves a revision to a project, or to Unfiled when `project_id` is none.
#[tauri::command]
pub fn move_revision(
    store: State<'_, Store>,
    revision_id: i64,
    project_id: Option<i64>,
) -> Result<(), String> {
    projects::move_revision(&store, revision_id, project_id)
}

/// Renames a revision; a blank name removes it.
#[tauri::command]
pub fn rename_revision(
    store: State<'_, Store>,
    revision_id: i64,
    label: String,
) -> Result<(), String> {
    projects::rename_revision(&store, revision_id, &label)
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
    let (owned, embedder, asked) = (
        store.inner().clone(),
        Arc::clone(&embedder),
        question.clone(),
    );
    let (context, excerpts) = tauri::async_runtime::spawn_blocking(move || {
        let model = embedder.get().map_err(|error| error.to_string())?;
        let context = chat_context(&owned, first_chat(&owned, revision_id)?)?;
        let excerpts = retrieve_in_context(
            &owned,
            model.as_ref(),
            revision_id,
            &asked,
            context.previous_question.as_deref(),
            ASK_EXCERPTS,
        )?;
        Ok::<_, String>((context, excerpts))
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
    let answer = answer_question(
        &evaluation_provider(),
        &question,
        &context.recent,
        &excerpts,
        confirmed,
        Duration::from_secs(2),
    )
    .await?;
    // The question and its answer join the revision's chat. The answer is kept even if they
    // cannot be stored, and says so.
    Ok(keep_exchange(&store, revision_id, &question, answer))
}

/// The messages of a revision's chat, oldest first.
#[tauri::command]
pub fn chat_history(store: State<'_, Store>, revision_id: i64) -> Result<Vec<ChatMessage>, String> {
    read_chat(&store, first_chat(&store, revision_id)?)
}

/// Removes the chat of a revision, after the window has asked the person. Returns how many
/// messages there were.
#[tauri::command]
pub fn clear_chat(
    store: State<'_, Store>,
    lock: State<'_, AskLock>,
    revision_id: i64,
) -> Result<usize, String> {
    clear_chat_unless_asking(&store, &lock, revision_id)
}
