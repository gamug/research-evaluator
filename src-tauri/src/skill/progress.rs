//! Progress of a run and the way to cancel it. The run reports each step as it goes, and checks
//! the cancel token between steps: a step already sent to the model is not interrupted.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use serde::Serialize;

use super::Step;

/// The name of the event the frontend listens to.
pub const PROGRESS_EVENT: &str = "evaluation://progress";

/// Where a step is in the run.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum StepStatus {
    /// Waiting for its turn.
    Pending,
    /// Sent to the model.
    Running,
    /// Finished: it has a result, or its section is not in the document and there was nothing to
    /// evaluate (the report says which).
    Done,
    Failed,
    /// The run was cancelled before this step started.
    Cancelled,
}

/// The payload of [`PROGRESS_EVENT`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Progress {
    pub step: Step,
    pub status: StepStatus,
}

/// A flag a run checks between steps. Clones share the flag.
#[derive(Debug, Clone, Default)]
pub struct CancelToken(Arc<AtomicBool>);

impl CancelToken {
    pub fn cancel(&self) {
        self.0.store(true, Ordering::SeqCst);
    }

    pub fn is_cancelled(&self) -> bool {
        self.0.load(Ordering::SeqCst)
    }

    /// Clears the flag, for the next run.
    pub fn reset(&self) {
        self.0.store(false, Ordering::SeqCst);
    }
}

/// What a run reports to and what it listens to.
pub struct Observer<'a> {
    pub progress: &'a (dyn Fn(Progress) + Sync),
    pub cancel: CancelToken,
}

impl Observer<'_> {
    /// An observer that reports nowhere and is never cancelled.
    pub fn silent() -> Observer<'static> {
        Observer {
            progress: &|_| {},
            cancel: CancelToken::default(),
        }
    }
}
