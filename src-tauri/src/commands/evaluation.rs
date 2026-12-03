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
use crate::parser::parse_document;
use crate::parser::validate::validate_file;
use crate::skill::cost::{estimate_cost, CostEstimate, DEFAULT_CAP_USD};
use crate::skill::run::{evaluate_document, retry_steps as rerun_steps, EvaluationRun, RunReport};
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

    /// Starts a new evaluation of `document` and marks the session busy; false, and nothing
    /// changes, when a run is already going.
    fn begin(&self, document: Document, language: ReportLanguage) -> bool {
        let mut state = self.state();
        if state.busy {
            return false;
        }
        *state = SessionState {
            document: Some(document),
            language: Some(language),
            run: None,
            busy: true,
        };
        true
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

/// The settings key of the cost cap in US dollars.
const COST_CAP_KEY: &str = "cost_cap_usd";
/// The largest cap that can be set: a typing slip such as `5000` is refused.
const MAX_COST_CAP_USD: f64 = 1000.0;

/// The cost cap: the saved value, or the default when none is saved or the saved value is not a
/// usable number.
pub fn cost_cap_with(store: &Store) -> f64 {
    store
        .get(COST_CAP_KEY)
        .ok()
        .flatten()
        .and_then(|value| value.trim().parse::<f64>().ok())
        .filter(|cap| cap.is_finite() && (0.0..=MAX_COST_CAP_USD).contains(cap))
        .unwrap_or(DEFAULT_CAP_USD)
}

/// Saves the cost cap. A cap of zero asks before every evaluation.
pub fn set_cost_cap_with(store: &Store, cap_usd: f64) -> Result<(), String> {
    if !cap_usd.is_finite() || !(0.0..=MAX_COST_CAP_USD).contains(&cap_usd) {
        return Err(format!(
            "The cost cap must be a number from 0 to {MAX_COST_CAP_USD} dollars."
        ));
    }
    store
        .set(COST_CAP_KEY, &cap_usd.to_string())
        .map_err(|error| error.to_string())
}

/// The estimate the user sees before an evaluation, with the cap it is compared with.
#[derive(Debug, Clone, PartialEq, serde::Serialize)]
pub struct EvaluationEstimate {
    pub estimate: CostEstimate,
    pub cap_usd: f64,
    /// True when the estimate is above the cap: the user must confirm before the model is called.
    pub needs_confirmation: bool,
}

/// Estimates the cost of evaluating `document`. Refuses without consent, like every evaluation
/// command.
pub fn estimate_evaluation_with(
    store: &Store,
    document: &Document,
) -> Result<EvaluationEstimate, String> {
    require_consent(store)?;
    let estimate = estimate_cost(document);
    let cap_usd = cost_cap_with(store);
    Ok(EvaluationEstimate {
        needs_confirmation: estimate.exceeds(cap_usd),
        estimate,
        cap_usd,
    })
}

/// Starts the evaluation of `document` and returns the report. Above the cap, nothing is sent
/// unless `confirmed` is true; a section too long for the model is never sent cut down, so the
/// evaluation does not start.
pub async fn start_evaluation_with<P: LlmProvider>(
    store: &Store,
    session: &EvaluationSession,
    provider: &P,
    document: Document,
    language: ReportLanguage,
    confirmed: bool,
) -> Result<RunReport, String> {
    let estimate = estimate_evaluation_with(store, &document)?;
    if !estimate.estimate.over_limit.is_empty() {
        let names: Vec<&str> = estimate
            .estimate
            .over_limit
            .iter()
            .map(|s| s.key())
            .collect();
        return Err(format!(
            "These sections are too long for the model and are not cut down: {}.",
            names.join(", ")
        ));
    }
    if estimate.needs_confirmation && !confirmed {
        return Err(format!(
            "Confirmation is required: the estimated cost (${:.2}) is above the cap (${:.2}).",
            estimate.estimate.usd, estimate.cap_usd
        ));
    }
    if !session.begin(document.clone(), language) {
        return Err("An evaluation is already running.".to_owned());
    }
    let run = evaluate_document(&document, provider, language).await;
    let report = run.report();
    session.release(Some(run));
    Ok(report)
}

/// Reads the document at `path` on a worker thread, so a large file does not block the app.
async fn read_document(path: String) -> Result<Document, String> {
    tauri::async_runtime::spawn_blocking(move || {
        parse_document(Path::new(&path)).map_err(|error| error.to_string())
    })
    .await
    .map_err(|_| "The file could not be read.".to_owned())?
}

/// Estimates the cost of evaluating the file at `path`.
#[tauri::command]
pub async fn estimate_evaluation(
    store: State<'_, Store>,
    path: String,
) -> Result<EvaluationEstimate, String> {
    require_consent(&store)?;
    let document = read_document(path).await?;
    estimate_evaluation_with(&store, &document)
}

/// Starts the evaluation of the file at `path`. `language` is `en` or `es`; `confirmed` is true
/// when the user accepted a cost above the cap.
#[tauri::command]
pub async fn start_evaluation(
    store: State<'_, Store>,
    session: State<'_, EvaluationSession>,
    path: String,
    language: String,
    confirmed: bool,
) -> Result<RunReport, String> {
    require_consent(&store)?;
    let language = ReportLanguage::from_code(&language)
        .ok_or_else(|| "The report language must be en or es.".to_owned())?;
    let document = read_document(path).await?;
    start_evaluation_with(
        &store,
        &session,
        &evaluation_provider(),
        document,
        language,
        confirmed,
    )
    .await
}

/// The cost cap in dollars.
#[tauri::command]
pub fn get_cost_cap(store: State<'_, Store>) -> f64 {
    cost_cap_with(&store)
}

/// Saves the cost cap in dollars.
#[tauri::command]
pub fn set_cost_cap(store: State<'_, Store>, cap_usd: f64) -> Result<(), String> {
    set_cost_cap_with(&store, cap_usd)
}
