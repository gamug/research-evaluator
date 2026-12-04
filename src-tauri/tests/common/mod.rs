//! Helpers shared by the indexing tests.
#![allow(dead_code)]

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Condvar, Mutex};
use std::time::Duration;

use research_evaluator_lib::config::index_worker::IndexObserver;
use research_evaluator_lib::config::revision_text::IndexState;
use research_evaluator_lib::config::vectors::VECTOR_DIMENSION;
use research_evaluator_lib::embed::fake::FakeEmbedder;
use research_evaluator_lib::embed::{EmbedError, Embedder};

/// A door the embedder waits at until the test opens it.
#[derive(Default)]
pub struct Gate {
    open: Mutex<bool>,
    changed: Condvar,
}

impl Gate {
    pub fn closed() -> Arc<Self> {
        Arc::new(Self::default())
    }

    pub fn open(&self) {
        *self.open.lock().unwrap() = true;
        self.changed.notify_all();
    }

    fn wait(&self) {
        let mut open = self.open.lock().unwrap();
        while !*open {
            open = self.changed.wait(open).unwrap();
        }
    }
}

/// A fake embedder that can wait at a gate, fail, and count what happens to it.
pub struct Probe {
    inner: FakeEmbedder,
    gate: Option<Arc<Gate>>,
    pub calls: AtomicUsize,
    active: AtomicUsize,
    pub max_active: AtomicUsize,
    /// How many of the next calls fail.
    pub failures: AtomicUsize,
    /// How many of the next calls panic, as a native library might.
    pub panics: AtomicUsize,
    pub pause: Duration,
}

impl Probe {
    pub fn new() -> Self {
        Self {
            inner: FakeEmbedder::new(VECTOR_DIMENSION),
            gate: None,
            calls: AtomicUsize::new(0),
            active: AtomicUsize::new(0),
            max_active: AtomicUsize::new(0),
            failures: AtomicUsize::new(0),
            panics: AtomicUsize::new(0),
            pause: Duration::ZERO,
        }
    }

    pub fn behind(gate: &Arc<Gate>) -> Self {
        Self {
            gate: Some(Arc::clone(gate)),
            ..Self::new()
        }
    }

    pub fn failing(times: usize) -> Self {
        let probe = Self::new();
        probe.failures.store(times, Ordering::SeqCst);
        probe
    }

    pub fn panicking(times: usize) -> Self {
        let probe = Self::new();
        probe.panics.store(times, Ordering::SeqCst);
        probe
    }

    pub fn slow() -> Self {
        Self {
            pause: Duration::from_millis(40),
            ..Self::new()
        }
    }
}

impl Embedder for Probe {
    fn dimension(&self) -> usize {
        self.inner.dimension()
    }

    fn model_id(&self) -> &str {
        self.inner.model_id()
    }

    fn embed(&self, texts: &[String]) -> Result<Vec<Vec<f32>>, EmbedError> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        let now = self.active.fetch_add(1, Ordering::SeqCst) + 1;
        self.max_active.fetch_max(now, Ordering::SeqCst);
        if let Some(gate) = &self.gate {
            gate.wait();
        }
        if !self.pause.is_zero() {
            std::thread::sleep(self.pause);
        }
        self.active.fetch_sub(1, Ordering::SeqCst);
        if self
            .panics
            .try_update(Ordering::SeqCst, Ordering::SeqCst, |n| n.checked_sub(1))
            .is_ok()
        {
            panic!("the native embedder crashed");
        }
        if self
            .failures
            .try_update(Ordering::SeqCst, Ordering::SeqCst, |n| n.checked_sub(1))
            .is_ok()
        {
            return Err(EmbedError(
                "The embedding model failed: test failure".to_owned(),
            ));
        }
        self.inner.embed(texts)
    }
}

/// Records every state change the worker reports.
#[derive(Default)]
pub struct Recorder {
    pub events: Mutex<Vec<(i64, IndexState, Option<String>)>>,
}

impl IndexObserver for Recorder {
    fn changed(&self, revision_id: i64, state: IndexState, error: Option<&str>) {
        self.events
            .lock()
            .unwrap()
            .push((revision_id, state, error.map(str::to_owned)));
    }
}

impl Recorder {
    pub fn states_of(&self, revision_id: i64) -> Vec<IndexState> {
        self.events
            .lock()
            .unwrap()
            .iter()
            .filter(|(id, _, _)| *id == revision_id)
            .map(|(_, state, _)| *state)
            .collect()
    }
}
