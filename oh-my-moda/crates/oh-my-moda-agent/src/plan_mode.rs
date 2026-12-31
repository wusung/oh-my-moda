use oh_my_moda_config::settings::PermissionMode;
use std::sync::{Arc, Mutex, atomic::{AtomicUsize, Ordering}};

/// Shared mutable permission-mode override.
///
/// EnterPlanMode/ExitPlanMode write to it; `AgenticLoop` reads it to decide the
/// effective mode for the plan-mode short-circuit in `loop_.rs`. All instances
/// cloned from the same `PlanModeState` share the underlying `Arc<Mutex<>>`,
/// so a tool writing to its copy is observed by the loop.
///
/// `overrides` 紀錄從父會話或代理檔套用的權限模式（D-313：巢狀子代理以「上一層的有效
/// 模式」為準）。`get()` 從 `inner` 開始，逐筆套用：目前值為 `Manual` 或 `DontAsk` 時
/// 換成該筆，其他值不變。`set()` 行為不變。
#[derive(Clone, Default)]
pub struct PlanModeState {
    inner: Arc<Mutex<PermissionMode>>,
    overrides: Vec<PermissionMode>,
}

impl PlanModeState {
    pub fn new(mode: PermissionMode) -> Self {
        Self { inner: Arc::new(Mutex::new(mode)), overrides: Vec::new() }
    }
    pub fn set(&self, mode: PermissionMode) {
        *self.inner.lock().expect("plan mode lock poisoned") = mode;
    }
    /// 傳回共用同一 `inner`、並在後面加一筆覆寫的新狀態（D-313：父會話切換後，
    /// 執行中的子代理下一次 `get()` 即跟著變）。
    pub fn with_override(&self, mode: PermissionMode) -> Self {
        let mut overrides = self.overrides.clone();
        overrides.push(mode);
        Self { inner: self.inner.clone(), overrides }
    }
    pub fn get(&self) -> PermissionMode {
        let mut mode = *self.inner.lock().expect("plan mode lock poisoned");
        for &override_mode in &self.overrides {
            if matches!(mode, PermissionMode::Manual | PermissionMode::DontAsk) {
                mode = override_mode;
            }
        }
        mode
    }
}

#[cfg(test)]
mod tests;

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
