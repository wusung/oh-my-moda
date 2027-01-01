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
/// 換成該筆，其他值不變。`set()` 行為不變，並觸發 `on_change`（僅主代理設定，用於
/// 把有效模式寫回背景工作階段紀錄；子代理不寫）。
#[derive(Default)]
pub struct PlanModeState {
    inner: Arc<Mutex<PermissionMode>>,
    overrides: Vec<PermissionMode>,
    /// 模式變更時的回呼。`clone` 與 `with_override` 不複製（子代理不寫紀錄）。
    on_change: Option<Arc<dyn Fn(PermissionMode) + Send + Sync>>,
}

impl Clone for PlanModeState {
    fn clone(&self) -> Self {
        // on_change 不複製：只有主代理寫入背景工作階段紀錄，子代理不寫。
        Self { inner: self.inner.clone(), overrides: self.overrides.clone(), on_change: None }
    }
}

impl PlanModeState {
    pub fn new(mode: PermissionMode) -> Self {
        Self { inner: Arc::new(Mutex::new(mode)), overrides: Vec::new(), on_change: None }
    }
    pub fn set(&self, mode: PermissionMode) {
        *self.inner.lock().expect("plan mode lock poisoned") = mode;
        if let Some(cb) = &self.on_change {
            cb(mode);
        }
    }
    /// 傳回共用同一 `inner`、並在後面加一筆覆寫的新狀態（D-313：父會話切換後，
    /// 執行中的子代理下一次 `get()` 即跟著變）。
    pub fn with_override(&self, mode: PermissionMode) -> Self {
        let mut overrides = self.overrides.clone();
        overrides.push(mode);
        Self { inner: self.inner.clone(), overrides, on_change: None }
    }
    /// 僅主代理呼叫：設定模式變更後寫回背景工作階段紀錄的回呼（D-397）。
    pub fn with_on_change(mut self, cb: Arc<dyn Fn(PermissionMode) + Send + Sync>) -> Self {
        self.on_change = Some(cb);
        self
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
