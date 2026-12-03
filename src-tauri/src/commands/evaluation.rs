//! Commands for the evaluation flow. Every command that can send text to the model begins by
//! checking the stored consent in Rust, because the frontend gate alone can be bypassed
//! (FR-017). `inspect_file` is the exception: it only reads the file on this machine.

use std::path::Path;
use std::sync::{Arc, Mutex};

use tauri::State;

use super::consent::consent_accepted_with;
use crate::config::secrets::os_store;
use crate::config::store::Store;
use crate::llm::{DeepSeekProvider, LlmProvider, DEEPSEEK_BASE_URL};
use crate::parser::model::{Document, FileKind};
use crate::parser::validate::validate_file;
use crate::skill::run::{retry_steps as rerun_steps, EvaluationRun, RunReport};
use crate::skill::{ReportLanguage, Step};

/// The kind of file as the frontend names it, or the reason it cannot be evaluated.
pub fn inspect_file_with(path: &Path) -> Result<&'static str, String> {
    validate_file(path)
        .map(|kind| match kind {
            FileKind::Pdf => "pdf",
            FileKind::Docx => "docx",
        })
        .map_err(|error| error.to_string())
}

#[tauri::command]
pub fn inspect_file(path: String) -> Result<String, String> {
    inspect_file_with(Path::new(&path)).map(str::to_owned)
}

/// The refusal every evaluation command gives when the first-run notice was not accepted.
pub fn require_consent(store: &Store) -> Result<(), String> {
    if consent_accepted_with(store) {
        Ok(())
    } else {
        Err(
            "Consent is required: accept the notice about sending text to DeepSeek before evaluating a document.".to_owned(),
        )
    }
}

#[derive(Default)]
struct SessionState {
    document: Option<Document>,
    language: Option<ReportLanguage>,
    run: Option<EvaluationRun>,
    busy: bool,
}

/// The evaluation in progress: the parsed document and the results so far, kept in the backend
/// so a retry can rerun some steps without the frontend sending the document again.
#[derive(Default)]
pub struct EvaluationSession {
    inner: Mutex<SessionState>,
}

impl EvaluationSession {
    fn state(&self) -> std::sync::MutexGuard<'_, SessionState> {
        // A panic while the lock is held leaves plain data behind, so it is still usable.
        self.inner
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    /// Starts a new evaluation of `document`; earlier results are dropped.
    pub fn start(&self, document: Document, language: ReportLanguage) {
        *self.state() = SessionState {
            document: Some(document),
            language: Some(language),
            run: None,
            busy: false,
        };
    }

    /// Stores the results of a run.
    pub fn set_run(&self, run: EvaluationRun) {
        self.state().run = Some(run);
    }

    /// Marks the session busy; false when a run is already going.
    pub fn try_lock_for_run(&self) -> bool {
        let mut state = self.state();
        if state.busy {
            return false;
        }
        state.busy = true;
        true
    }

    fn release(&self, run: Option<EvaluationRun>) {
        let mut state = self.state();
        state.busy = false;
        if let Some(run) = run {
            state.run = Some(run);
        }
    }

    fn snapshot(&self) -> Option<(Document, ReportLanguage, EvaluationRun)> {
        let state = self.state();
        Some((state.document.clone()?, state.language?, state.run.clone()?))
    }
}

/// Reruns `steps` of the current evaluation and returns the whole run. Refuses first without
/// consent, then while another run is going, then when there is nothing to retry.
pub async fn retry_steps_with<P: LlmProvider>(
    store: &Store,
    session: &EvaluationSession,
    provider: &P,
    steps: &[Step],
) -> Result<RunReport, String> {
    require_consent(store)?;
    if !session.try_lock_for_run() {
        return Err("An evaluation is already running.".to_owned());
    }
    let Some((document, language, previous)) = session.snapshot() else {
        session.release(None);
        return Err("There is no evaluation to retry.".to_owned());
    };
    let run = rerun_steps(&document, provider, language, previous, steps).await;
    let report = run.report();
    session.release(Some(run));
    Ok(report)
}

/// The provider for evaluations: the key is read from the Credential Manager on each call.
fn evaluation_provider() -> DeepSeekProvider {
    DeepSeekProvider::new(DEEPSEEK_BASE_URL.to_owned())
        .with_key_source(Arc::new(|| os_store().ok()?.load_api_key().ok().flatten()))
}

/// Reruns the given steps of the current evaluation.
#[tauri::command]
pub async fn retry_steps(
    store: State<'_, Store>,
    session: State<'_, EvaluationSession>,
    steps: Vec<Step>,
) -> Result<RunReport, String> {
    retry_steps_with(&store, &session, &evaluation_provider(), &steps).await
}
