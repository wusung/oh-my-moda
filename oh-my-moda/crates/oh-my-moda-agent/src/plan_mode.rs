use oh_my_moda_config::settings::PermissionMode;
use std::sync::{Arc, Mutex, atomic::{AtomicUsize, Ordering}};

/// Shared mutable permission-mode override.
///
/// EnterPlanMode/ExitPlanMode write to it; `AgenticLoop` reads it to decide the
/// effective mode for the plan-mode short-circuit in `loop_.rs`. All instances
/// cloned from the same `PlanModeState` share the underlying `Arc<Mutex<>>`,
/// so a tool writing to its copy is observed by the loop.
#[derive(Clone, Default)]
pub struct PlanModeState {
    inner: Arc<Mutex<PermissionMode>>,
}

impl PlanModeState {
    pub fn new(mode: PermissionMode) -> Self {
        Self { inner: Arc::new(Mutex::new(mode)) }
    }
    pub fn set(&self, mode: PermissionMode) {
        *self.inner.lock().expect("plan mode lock poisoned") = mode;
    }
    pub fn get(&self) -> PermissionMode {
        *self.inner.lock().expect("plan mode lock poisoned")
    }
}

/// Monotonic sequence generator for plan file names (`<session-id>-<seq>.md`).
#[derive(Clone, Default)]
pub struct PlanSeq {
    inner: Arc<AtomicUsize>,
}

impl PlanSeq {
    pub fn next(&self) -> usize {
        self.inner.fetch_add(1, Ordering::SeqCst) + 1
    }
}
