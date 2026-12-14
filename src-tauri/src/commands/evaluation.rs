//! Commands for the evaluation flow. Every command that can send text to the model begins by
//! checking the stored consent in Rust, because the frontend gate alone can be bypassed
//! (FR-017). `inspect_file` is the exception: it only reads the file on this machine.

use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use tauri::{Emitter, State};

use super::consent::consent_accepted_with;
use crate::config::history::{save_revision, update_revision};
use crate::config::index_worker::IndexHandle;
use crate::config::projects::find_duplicate;
use crate::config::secrets::os_store;
use crate::config::store::Store;
use crate::llm::{DeepSeekProvider, LlmProvider, DEEPSEEK_BASE_URL};
use crate::parser::fingerprint::fingerprint;
use crate::parser::model::{Document, FileKind, SectionKind};
use crate::parser::outline::{apply_outline, section_starts, OutlineEntry, OutlineSource};
use crate::parser::validate::validate_file;
use crate::parser::{parse_document, parse_for_outline, ParseError};
use crate::skill::cost::{estimate_cost, CostEstimate, DEFAULT_CAP_USD};
use crate::skill::outline::{self, OutlineEstimate};
use crate::skill::progress::{CancelToken, Observer, Progress, PROGRESS_EVENT};
use crate::skill::retry::BASE_DELAY;
use crate::skill::run::{
    evaluate_document_observed, retry_steps_observed, EvaluationRun, RunReport,
};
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

/// The project an evaluation belongs to (none means Unfiled), and the revision it was stored as.
/// A retried step updates that revision instead of adding another.
#[derive(Debug, Clone, PartialEq)]
pub struct ProjectBinding {
    pub project_id: Option<i64>,
    pub label: Option<String>,
    pub revision_id: Option<i64>,
}

impl ProjectBinding {
    /// A project choice for a new evaluation, before any revision is stored. Pass `None` for an
    /// evaluation that belongs to no project.
    pub fn new(project_id: impl Into<Option<i64>>, label: Option<String>) -> Self {
        Self {
            project_id: project_id.into(),
            label,
            revision_id: None,
        }
    }

    /// An evaluation that belongs to no project.
    fn unfiled() -> Self {
        Self::new(None, None)
    }
}

#[derive(Default)]
struct SessionState {
    document: Option<Document>,
    language: Option<ReportLanguage>,
    run: Option<EvaluationRun>,
    busy: bool,
    project: Option<ProjectBinding>,
}

/// The evaluation in progress: the parsed document and the results so far, kept in the backend
/// so a retry can rerun some steps without the frontend sending the document again.
#[derive(Default)]
pub struct EvaluationSession {
    inner: Mutex<SessionState>,
    /// Kept outside the lock so cancelling never waits for a run.
    cancel: CancelToken,
    /// Where a saved revision is queued to have its text indexed in the background. Absent in
    /// tests and tools that do not index.
    indexer: std::sync::OnceLock<IndexHandle>,
}

impl EvaluationSession {
    fn state(&self) -> std::sync::MutexGuard<'_, SessionState> {
        // A panic while the lock is held leaves plain data behind, so it is still usable.
        self.inner
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    /// Sets the queue that revisions are indexed through. It can be set once.
    pub fn set_indexer(&self, indexer: IndexHandle) {
        let _ = self.indexer.set(indexer);
    }

    /// Queues the text of a saved revision for indexing. A failure to queue is not an error for
    /// the evaluation: the revision is kept and the text can be added later.
    fn queue_index(&self, revision_id: i64, document: &Document) {
        if let Some(indexer) = self.indexer.get() {
            let _ = indexer.enqueue(revision_id, document.clone());
        }
    }

    /// Starts a new evaluation of `document`; earlier results are dropped.
    pub fn start(&self, document: Document, language: ReportLanguage) {
        *self.state() = SessionState {
            document: Some(document),
            language: Some(language),
            run: None,
            busy: false,
            project: None,
        };
    }

    /// Stores the results of a run.
    pub fn set_run(&self, run: EvaluationRun) {
        self.state().run = Some(run);
    }

    /// Starts a new evaluation of `document` and marks the session busy; false, and nothing
    /// changes, when a run is already going.
    fn begin(
        &self,
        document: Document,
        language: ReportLanguage,
        project: Option<ProjectBinding>,
    ) -> bool {
        let mut state = self.state();
        if state.busy {
            return false;
        }
        *state = SessionState {
            document: Some(document),
            language: Some(language),
            run: None,
            busy: true,
            project,
        };
        self.cancel.reset();
        true
    }

    /// Asks the run in progress to stop before its next step. False, and nothing happens, when
    /// no run is going, so a stale request cannot cancel the next run.
    pub fn cancel_run(&self) -> bool {
        let running = self.state().busy;
        if running {
            self.cancel.cancel();
        }
        running
    }

    /// Marks the session busy; false when a run is already going.
    pub fn try_lock_for_run(&self) -> bool {
        let mut state = self.state();
        if state.busy {
            return false;
        }
        state.busy = true;
        self.cancel.reset();
        true
    }

    fn project(&self) -> Option<ProjectBinding> {
        self.state().project.clone()
    }

    fn set_revision(&self, id: i64) {
        self.state()
            .project
            .get_or_insert_with(ProjectBinding::unfiled)
            .revision_id = Some(id);
    }

    fn release(&self, run: Option<EvaluationRun>) {
        let mut state = self.state();
        state.busy = false;
        if let Some(run) = run {
            state.run = Some(run);
        }
    }

    pub(crate) fn snapshot(&self) -> Option<(Document, ReportLanguage, EvaluationRun)> {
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
    retry_steps_observed_with(store, session, provider, steps, &|_| {}).await
}

/// Like [`retry_steps_with`], reporting each rerun step to `on_progress`.
pub async fn retry_steps_observed_with<P: LlmProvider>(
    store: &Store,
    session: &EvaluationSession,
    provider: &P,
    steps: &[Step],
    on_progress: &(dyn Fn(Progress) + Sync),
) -> Result<RunReport, String> {
    require_consent(store)?;
    if !session.try_lock_for_run() {
        return Err("An evaluation is already running.".to_owned());
    }
    let Some((document, language, previous)) = session.snapshot() else {
        session.release(None);
        return Err("There is no evaluation to retry.".to_owned());
    };
    let observer = Observer {
        progress: on_progress,
        cancel: session.cancel.clone(),
    };
    let run = retry_steps_observed(
        &document, provider, language, previous, steps, BASE_DELAY, &observer,
    )
    .await;
    let mut report = run.report(&document, language);
    save_result(store, session, &document, &mut report);
    session.release(Some(run));
    Ok(report)
}

/// The provider for evaluations: the key is read from the Credential Manager on each call.
pub fn evaluation_provider() -> DeepSeekProvider {
    DeepSeekProvider::new(DEEPSEEK_BASE_URL.to_owned())
        .with_key_source(Arc::new(|| os_store().ok()?.load_api_key().ok().flatten()))
}

/// Reruns the given steps of the current evaluation.
#[tauri::command]
pub async fn retry_steps(
    app: tauri::AppHandle,
    store: State<'_, Store>,
    session: State<'_, EvaluationSession>,
    steps: Vec<Step>,
) -> Result<RunReport, String> {
    let emit = progress_emitter(app);
    retry_steps_observed_with(&store, &session, &evaluation_provider(), &steps, &emit).await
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

/// Refuses a document whose content is already a revision of `project_id` (no project means
/// among the Unfiled revisions), with the sentence that names the revision. Nothing is sent to
/// the model and no cost is estimated.
pub fn refuse_duplicate_with(
    store: &Store,
    document: &Document,
    project_id: Option<i64>,
) -> Result<(), String> {
    let whole = fingerprint(document).whole;
    match find_duplicate(store, project_id, &whole)? {
        Some(duplicate) => Err(duplicate.message()),
        None => Ok(()),
    }
}

/// Like [`estimate_evaluation_with`] for an evaluation inside a project: a duplicate is refused
/// before the cost is estimated.
pub fn estimate_in_project_with(
    store: &Store,
    document: &Document,
    project_id: Option<i64>,
) -> Result<EvaluationEstimate, String> {
    require_consent(store)?;
    refuse_duplicate_with(store, document, project_id)?;
    estimate_evaluation_with(store, document)
}

/// Like [`start_evaluation_observed_with`] for an evaluation inside a project: a duplicate is
/// refused before anything else, so the model is never called for it.
pub async fn start_in_project_with<P: LlmProvider>(
    store: &Store,
    session: &EvaluationSession,
    provider: &P,
    document: Document,
    confirmed: bool,
    project: Option<ProjectBinding>,
    on_progress: &(dyn Fn(Progress) + Sync),
) -> Result<RunReport, String> {
    require_consent(store)?;
    refuse_duplicate_with(
        store,
        &document,
        project.as_ref().and_then(|p| p.project_id),
    )?;
    start_run(
        store,
        session,
        provider,
        document,
        confirmed,
        project,
        on_progress,
    )
    .await
}

/// Starts the evaluation of `document` and returns the report. Above the cap, nothing is sent
/// unless `confirmed` is true; a section too long for the model is never sent cut down, so the
/// evaluation does not start.
pub async fn start_evaluation_with<P: LlmProvider>(
    store: &Store,
    session: &EvaluationSession,
    provider: &P,
    document: Document,
    confirmed: bool,
) -> Result<RunReport, String> {
    start_evaluation_observed_with(store, session, provider, document, confirmed, &|_| {}).await
}

/// Like [`start_evaluation_with`], reporting each step to `on_progress`.
pub async fn start_evaluation_observed_with<P: LlmProvider>(
    store: &Store,
    session: &EvaluationSession,
    provider: &P,
    document: Document,
    confirmed: bool,
    on_progress: &(dyn Fn(Progress) + Sync),
) -> Result<RunReport, String> {
    start_run(
        store,
        session,
        provider,
        document,
        confirmed,
        None,
        on_progress,
    )
    .await
}

async fn start_run<P: LlmProvider>(
    store: &Store,
    session: &EvaluationSession,
    provider: &P,
    document: Document,
    confirmed: bool,
    project: Option<ProjectBinding>,
    on_progress: &(dyn Fn(Progress) + Sync),
) -> Result<RunReport, String> {
    let estimate = estimate_evaluation_with(store, &document)?;
    // The language is read from the settings when the evaluation starts, so a change in Settings
    // applies to the next evaluation and not to one in progress.
    let language = report_language_with(store);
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
    if !session.begin(document.clone(), language, project) {
        return Err("An evaluation is already running.".to_owned());
    }
    let observer = Observer {
        progress: on_progress,
        cancel: session.cancel.clone(),
    };
    let run =
        evaluate_document_observed(&document, provider, language, BASE_DELAY, &observer).await;
    let mut report = run.report(&document, language);
    save_result(store, session, &document, &mut report);
    session.release(Some(run));
    Ok(report)
}

/// A heading the model proposes, with the size of the section it would open.
#[derive(Debug, Clone, PartialEq, serde::Serialize)]
pub struct ProposedHeading {
    pub line: usize,
    pub kind: SectionKind,
    pub title: String,
    /// The characters of the section's text.
    pub chars: usize,
}

/// The sections the model proposes, for the user to review.
#[derive(Debug, Clone, PartialEq, serde::Serialize)]
pub struct OutlineProposal {
    pub entries: Vec<ProposedHeading>,
}

/// Estimates the cost of proposing the sections of `source`. A file with no text, or a
/// duplicate, is refused first, so nothing is paid for a file that could not be evaluated.
pub fn estimate_outline_with(
    store: &Store,
    source: &OutlineSource,
    project_id: Option<i64>,
) -> Result<OutlineEstimate, String> {
    require_consent(store)?;
    if source.lines.iter().all(|line| line.is_empty()) {
        return Err(ParseError::NoText.to_string());
    }
    refuse_duplicate_with(store, &source.document, project_id)?;
    outline::estimate(&source.lines)
}

/// Asks the model for the headings of `source`. The same refusals as the estimate apply.
pub async fn propose_outline_with<P: LlmProvider>(
    store: &Store,
    provider: &P,
    source: &OutlineSource,
    project_id: Option<i64>,
    base_delay: Duration,
) -> Result<OutlineProposal, String> {
    estimate_outline_with(store, source, project_id)?;
    let entries = outline::propose(provider, &source.lines, base_delay)
        .await
        .map_err(|error| error.to_string())?;
    if entries.is_empty() {
        return Err("The model found no section heading. Nothing was evaluated.".to_owned());
    }
    let document = apply_outline(source.clone(), &entries).map_err(|error| error.to_string())?;
    // The document can hold more sections than were proposed (the reference list), so each
    // heading is found by its line.
    let starts = section_starts(&source.lines, &entries);
    let entries = entries
        .into_iter()
        .map(|entry| ProposedHeading {
            chars: starts
                .keys()
                .zip(&document.sections)
                .find(|(line, _)| **line == entry.line)
                .map_or(0, |(_, section)| section.text.chars().count()),
            line: entry.line,
            kind: entry.kind,
            title: entry.title,
        })
        .collect();
    Ok(OutlineProposal { entries })
}

/// Reads the document at `path`, with the sections of the confirmed outline when there is one.
pub fn read_document_with(
    path: &Path,
    outline: Option<&[OutlineEntry]>,
) -> Result<Document, String> {
    match outline {
        None => parse_document(path).map_err(|error| error.to_string()),
        Some(entries) => {
            let source = parse_for_outline(path).map_err(|error| error.to_string())?;
            apply_outline(source, entries).map_err(|error| error.to_string())
        }
    }
}

/// Reads the document on a worker thread, so a large file does not block the app.
async fn read_document(
    path: String,
    outline: Option<Vec<OutlineEntry>>,
) -> Result<Document, String> {
    tauri::async_runtime::spawn_blocking(move || {
        read_document_with(Path::new(&path), outline.as_deref())
    })
    .await
    .map_err(|_| "The file could not be read.".to_owned())?
}

async fn read_source(path: String) -> Result<OutlineSource, String> {
    tauri::async_runtime::spawn_blocking(move || {
        parse_for_outline(Path::new(&path)).map_err(|error| error.to_string())
    })
    .await
    .map_err(|_| "The file could not be read.".to_owned())?
}

/// Estimates the cost of proposing the sections of the file at `path`.
#[tauri::command]
pub async fn estimate_outline(
    store: State<'_, Store>,
    path: String,
    project_id: Option<i64>,
) -> Result<OutlineEstimate, String> {
    require_consent(&store)?;
    let source = read_source(path).await?;
    estimate_outline_with(&store, &source, project_id)
}

/// Sends the line openings of the file at `path` to the model and returns the headings it
/// proposes. The window asks the user to confirm before calling this.
#[tauri::command]
pub async fn propose_outline(
    store: State<'_, Store>,
    path: String,
    project_id: Option<i64>,
) -> Result<OutlineProposal, String> {
    require_consent(&store)?;
    let source = read_source(path).await?;
    propose_outline_with(
        &store,
        &evaluation_provider(),
        &source,
        project_id,
        BASE_DELAY,
    )
    .await
}

/// Estimates the cost of evaluating the file at `path`.
#[tauri::command]
pub async fn estimate_evaluation(
    store: State<'_, Store>,
    path: String,
    project_id: Option<i64>,
    outline: Option<Vec<OutlineEntry>>,
) -> Result<EvaluationEstimate, String> {
    require_consent(&store)?;
    let document = read_document(path, outline).await?;
    estimate_in_project_with(&store, &document, project_id)
}

/// Starts the evaluation of the file at `path`, in the language of the settings; `confirmed` is true
/// when the user accepted a cost above the cap.
#[tauri::command]
#[allow(clippy::too_many_arguments)] // the window passes each one by name
pub async fn start_evaluation(
    app: tauri::AppHandle,
    store: State<'_, Store>,
    session: State<'_, EvaluationSession>,
    path: String,
    confirmed: bool,
    project_id: Option<i64>,
    label: Option<String>,
    outline: Option<Vec<OutlineEntry>>,
) -> Result<RunReport, String> {
    require_consent(&store)?;
    let document = read_document(path, outline).await?;
    let emit = progress_emitter(app);
    start_in_project_with(
        &store,
        &session,
        &evaluation_provider(),
        document,
        confirmed,
        Some(ProjectBinding::new(project_id, label)),
        &emit,
    )
    .await
}

/// Sends each progress report to the frontend as the `evaluation://progress` event. A report
/// that cannot be delivered is dropped: the run does not depend on anyone listening.
fn progress_emitter(app: tauri::AppHandle) -> impl Fn(Progress) + Sync {
    move |progress| {
        let _ = app.emit(PROGRESS_EVENT, progress);
    }
}

/// Stops the evaluation in progress before its next step. Resolves with whether a run was going.
/// A step already sent to the model finishes first.
#[tauri::command]
pub fn cancel_evaluation(
    store: State<'_, Store>,
    session: State<'_, EvaluationSession>,
) -> Result<bool, String> {
    cancel_evaluation_with(&store, &session)
}

/// The core of [`cancel_evaluation`]: consent first, like every evaluation command.
pub fn cancel_evaluation_with(store: &Store, session: &EvaluationSession) -> Result<bool, String> {
    require_consent(store)?;
    Ok(session.cancel_run())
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

/// The settings key of the report language.
const LANGUAGE_KEY: &str = "language";

/// The language evaluations are written in: the saved one, or English when none is saved or the
/// saved value is not a language the app knows.
pub fn report_language_with(store: &Store) -> ReportLanguage {
    store
        .get(LANGUAGE_KEY)
        .ok()
        .flatten()
        .and_then(|code| ReportLanguage::from_code(code.trim()))
        .unwrap_or(ReportLanguage::En)
}

/// Saves the report language (`en` or `es`).
pub fn set_report_language_with(store: &Store, code: &str) -> Result<(), String> {
    let language = ReportLanguage::from_code(code)
        .ok_or_else(|| "The language must be en or es.".to_owned())?;
    store
        .set(LANGUAGE_KEY, language.code())
        .map_err(|error| error.to_string())
}

/// The language evaluations are written in, as `en` or `es`.
#[tauri::command]
pub fn get_report_language(store: State<'_, Store>) -> String {
    report_language_with(&store).code().to_owned()
}

/// Saves the language evaluations are written in.
#[tauri::command]
pub fn set_report_language(store: State<'_, Store>, language: String) -> Result<(), String> {
    set_report_language_with(&store, &language)
}

/// Saves a complete evaluation as a revision, of its project or Unfiled when it has none, and
/// puts the revision's id in the report. A retried step updates the revision already stored. A
/// failure does not fail the evaluation: the user gets the result, and the report says it could
/// not be saved.
fn save_result(
    store: &Store,
    session: &EvaluationSession,
    document: &Document,
    report: &mut RunReport,
) {
    let project = session.project().unwrap_or_else(ProjectBinding::unfiled);
    if let Err(error) = save_in_project(store, session, &project, document, report) {
        report.save_error = Some(format!("The evaluation could not be saved: {error}"));
    }
}

fn save_in_project(
    store: &Store,
    session: &EvaluationSession,
    project: &ProjectBinding,
    document: &Document,
    report: &mut RunReport,
) -> Result<(), crate::config::store::StoreError> {
    if report.overall.is_none() {
        return Ok(());
    }
    match project.revision_id {
        Some(id) => {
            update_revision(store, id, report)?;
            report.revision_id = Some(id);
            Ok(())
        }
        None => {
            let id = save_revision(
                store,
                project.project_id,
                project.label.as_deref(),
                document,
                report,
            )?;
            session.set_revision(id);
            report.revision_id = Some(id);
            // After the revision is stored, and without waiting: the evaluation is returned first.
            session.queue_index(id, document);
            Ok(())
        }
    }
}
