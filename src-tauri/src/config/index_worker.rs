//! The background worker that indexes revisions, one at a time, after the evaluation has been
//! returned to the user (FR-028, adr-017). A revision is queued as `pending` with its document
//! held in memory; the worker loads the embedding model once, indexes the jobs in order at a lower
//! thread priority, and reports each change of state to an observer (the application turns those
//! into `index-state` events). Nothing here sends text anywhere.

use std::collections::HashMap;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::sync::mpsc::{channel, Sender};
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant};

use crate::embed::{EmbedError, Embedder};
use crate::parser::model::Document;

use super::indexing::index_revision;
use super::revision_text::{index_state, set_index_state, IndexState};
use super::store::Store;

/// The reason stored for an index that was running when the application closed.
pub const INTERRUPTED: &str = "Indexing was interrupted when the application closed.";

/// What the user is told when a retry has no document to work from.
const NOT_IN_MEMORY: &str =
    "The text of this revision is no longer in memory. Choose its file to add the text again.";

/// Hears every change of the index state of a revision.
pub trait IndexObserver: Send + Sync {
    fn changed(&self, revision_id: i64, state: IndexState, error: Option<&str>);
}

/// Loads the embedding model. The worker calls it when the first job arrives and keeps the
/// result, because loading checks 118 MB of model files. A failure is tried again with the next
/// job.
pub type EmbedderLoader = Box<dyn FnMut() -> Result<Arc<dyn Embedder>, EmbedError> + Send>;

struct Job {
    revision_id: i64,
    document: Document,
}

struct Shared {
    store: Store,
    observer: Arc<dyn IndexObserver>,
    /// Documents of jobs that failed, so a retry in the same session needs no file.
    held: Mutex<HashMap<i64, Document>>,
    /// Jobs queued or running.
    outstanding: Mutex<usize>,
    idle: Condvar,
}

impl Shared {
    fn finish_one(&self) {
        let mut outstanding = self.outstanding.lock().unwrap_or_else(|p| p.into_inner());
        *outstanding = outstanding.saturating_sub(1);
        self.idle.notify_all();
    }
}

/// A cheap handle to queue revisions for indexing from anywhere.
#[derive(Clone)]
pub struct IndexHandle {
    sender: Sender<Job>,
    shared: Arc<Shared>,
}

impl IndexHandle {
    /// Queues `document` as the text of `revision_id`. The revision must exist; the state turns
    /// `pending` at once and the observer is told. The call returns without waiting for any work.
    pub fn enqueue(&self, revision_id: i64, document: Document) -> Result<(), String> {
        if let Err(reason) = set_index_state(
            &self.shared.store,
            revision_id,
            IndexState::Pending,
            None,
            None,
        ) {
            // The usual cause is a revision deleted in the meantime; say that, not the SQL.
            return Err(if self.revision_exists(revision_id) {
                reason
            } else {
                "The revision does not exist.".to_owned()
            });
        }
        self.shared
            .observer
            .changed(revision_id, IndexState::Pending, None);
        *self
            .shared
            .outstanding
            .lock()
            .unwrap_or_else(|p| p.into_inner()) += 1;
        let job = Job {
            revision_id,
            document,
        };
        if self.sender.send(job).is_err() {
            self.shared.finish_one();
            // Leave no revision waiting for a worker that will never come.
            let message = "The indexing worker has stopped.";
            let _ = set_index_state(
                &self.shared.store,
                revision_id,
                IndexState::Failed,
                None,
                Some(message),
            );
            self.shared
                .observer
                .changed(revision_id, IndexState::Failed, Some(message));
            return Err(message.to_owned());
        }
        Ok(())
    }

    fn revision_exists(&self, revision_id: i64) -> bool {
        self.shared
            .store
            .with_connection(|connection| {
                connection.query_row(
                    "SELECT EXISTS(SELECT 1 FROM revisions WHERE id = ?1)",
                    [revision_id],
                    |row| row.get::<_, bool>(0),
                )
            })
            .unwrap_or(true)
    }

    /// How many failed documents are kept for a retry.
    pub fn held_documents(&self) -> usize {
        self.shared
            .held
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .len()
    }

    /// Queues a failed revision again, with the document the worker kept. Fails when nothing is
    /// kept, for instance after the application restarted.
    pub fn retry(&self, revision_id: i64) -> Result<(), String> {
        let document = self
            .shared
            .held
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .remove(&revision_id)
            .ok_or_else(|| NOT_IN_MEMORY.to_owned())?;
        self.enqueue(revision_id, document)
    }
}

/// The worker thread and its queue.
pub struct IndexWorker {
    handle: IndexHandle,
}

impl IndexWorker {
    /// Starts the worker thread. The thread ends when every handle is dropped.
    pub fn start(
        store: Store,
        mut loader: EmbedderLoader,
        observer: Arc<dyn IndexObserver>,
    ) -> Self {
        let (sender, receiver) = channel::<Job>();
        let shared = Arc::new(Shared {
            store,
            observer,
            held: Mutex::new(HashMap::new()),
            outstanding: Mutex::new(0),
            idle: Condvar::new(),
        });
        let worker_shared = Arc::clone(&shared);
        std::thread::Builder::new()
            .name("revision-indexer".to_owned())
            .spawn(move || {
                lower_priority();
                let mut embedder: Option<Arc<dyn Embedder>> = None;
                for job in receiver {
                    run_job(&worker_shared, &mut loader, &mut embedder, job);
                    worker_shared.finish_one();
                }
            })
            .expect("the indexing thread starts");
        Self {
            handle: IndexHandle { sender, shared },
        }
    }

    /// A handle to queue revisions from other threads.
    pub fn handle(&self) -> IndexHandle {
        self.handle.clone()
    }

    pub fn enqueue(&self, revision_id: i64, document: Document) -> Result<(), String> {
        self.handle.enqueue(revision_id, document)
    }

    pub fn retry(&self, revision_id: i64) -> Result<(), String> {
        self.handle.retry(revision_id)
    }

    /// Waits until no job is queued or running; false when `timeout` passes first.
    pub fn wait_until_idle(&self, timeout: Duration) -> bool {
        let deadline = Instant::now() + timeout;
        let shared = &self.handle.shared;
        let mut outstanding = shared.outstanding.lock().unwrap_or_else(|p| p.into_inner());
        while *outstanding > 0 {
            let Some(left) = deadline.checked_duration_since(Instant::now()) else {
                return false;
            };
            outstanding = shared
                .idle
                .wait_timeout(outstanding, left)
                .unwrap_or_else(|p| p.into_inner())
                .0;
        }
        true
    }
}

fn run_job(
    shared: &Shared,
    loader: &mut EmbedderLoader,
    embedder: &mut Option<Arc<dyn Embedder>>,
    job: Job,
) {
    let Job {
        revision_id,
        document,
    } = job;
    prune_held(shared);
    // A revision deleted while it waited has no index row any more (it went with the revision),
    // and one that is no longer `pending` belongs to a newer job. Either way, there is no work.
    match index_state(&shared.store, revision_id) {
        Ok(record) if record.state == IndexState::Pending => {}
        _ => return,
    }
    // The embedder is native code: a panic in it must fail this job, not end the thread, or no
    // later revision would be indexed until the application restarts.
    let outcome = catch_unwind(AssertUnwindSafe(|| {
        attempt(shared, loader, embedder, revision_id, &document)
    }));
    match outcome {
        Ok(Ok(())) => shared
            .observer
            .changed(revision_id, IndexState::Ready, None),
        Ok(Err(message)) => fail(shared, revision_id, document, &message),
        Err(panic) => {
            // Whatever state the model was left in, load it afresh for the next job.
            *embedder = None;
            let detail = panic
                .downcast_ref::<&str>()
                .map(|text| (*text).to_owned())
                .or_else(|| panic.downcast_ref::<String>().cloned())
                .unwrap_or_else(|| "unknown error".to_owned());
            fail(
                shared,
                revision_id,
                document,
                &format!("The embedding model crashed: {detail}"),
            );
        }
    }
}

/// Loads the model if needed and indexes one revision.
fn attempt(
    shared: &Shared,
    loader: &mut EmbedderLoader,
    embedder: &mut Option<Arc<dyn Embedder>>,
    revision_id: i64,
    document: &Document,
) -> Result<(), String> {
    if embedder.is_none() {
        *embedder = Some(loader().map_err(|error| error.0)?);
    }
    let Some(model) = embedder.as_ref() else {
        return Err("The embedding model is not loaded.".to_owned());
    };
    shared
        .observer
        .changed(revision_id, IndexState::Indexing, None);
    index_revision(&shared.store, model.as_ref(), revision_id, document)
}

/// Lets go of a held document once its revision is gone or no longer failed.
fn prune_held(shared: &Shared) {
    let mut held = shared.held.lock().unwrap_or_else(|p| p.into_inner());
    held.retain(|revision_id, _| {
        matches!(index_state(&shared.store, *revision_id), Ok(record) if record.state == IndexState::Failed)
    });
}

/// Records a failed job: the state, the observer and the document kept for a retry. A revision
/// that no longer exists has nothing to mark and nothing to keep.
fn fail(shared: &Shared, revision_id: i64, document: Document, message: &str) {
    let _ = set_index_state(
        &shared.store,
        revision_id,
        IndexState::Failed,
        None,
        Some(message),
    );
    match index_state(&shared.store, revision_id) {
        Ok(record) if record.state == IndexState::Failed => {
            shared
                .held
                .lock()
                .unwrap_or_else(|p| p.into_inner())
                .insert(revision_id, document);
            shared
                .observer
                .changed(revision_id, IndexState::Failed, Some(message));
        }
        _ => {}
    }
}

/// Runs the indexing thread below normal priority, so a long document does not slow the window
/// the user is working in.
#[cfg(windows)]
fn lower_priority() {
    const THREAD_PRIORITY_BELOW_NORMAL: i32 = -1;
    #[link(name = "kernel32")]
    extern "system" {
        fn GetCurrentThread() -> isize;
        fn SetThreadPriority(thread: isize, priority: i32) -> i32;
    }
    // SAFETY: both functions are plain Win32 calls with no pointers; `GetCurrentThread` returns
    // a pseudo-handle for the calling thread that needs no closing. A failure only means the
    // thread keeps its normal priority.
    unsafe {
        SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_BELOW_NORMAL);
    }
}

#[cfg(not(windows))]
fn lower_priority() {}
