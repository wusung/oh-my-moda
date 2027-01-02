//! REQ-175：模型選擇治理（availableModels／availableModelsMatch／deniedModels／enforceAvailableModels）。
//! 送出模型請求前的把關。D-411 僅查封鎖清單；D-415 補上允許清單。
//!
//! 本模組為純函式、無 I/O、無隨機，符合 NFR-175-04（判定決定性）。

use std::sync::Arc;

/// 判斷單一名稱是否應攔截請求；沒有設定時一律放行。
#[derive(Clone, Default)]
pub struct ModelGate {
    /// 回傳 `true` 表示該名稱被 `deniedModels` 封鎖（deny 優先於 allow，FR-175-06）。
    denied: Option<Arc<dyn Fn(&str) -> bool + Send + Sync>>,
    /// 回傳 `true` 表示該名稱在 `availableModels` 允許清單內；`None`＝不限制。
    allowed: Option<Arc<dyn Fn(&str) -> bool + Send + Sync>>,
}

impl ModelGate {
    pub fn new(denied: impl Fn(&str) -> bool + Send + Sync + 'static) -> Self {
        Self { denied: Some(Arc::new(denied)), allowed: None }
    }

    /// D-415：附加允許清單判斷。未設 `availableModels` 時不限制。
    pub fn with_allowed(mut self, allowed: impl Fn(&str) -> bool + Send + Sync + 'static) -> Self {
        self.allowed = Some(Arc::new(allowed));
        self
    }

    /// 自訂供應商的用戶端：`model` 是 `<id>/<名稱>`，`wire` 是供應商後的名稱，任一被封鎖就回錯。
    pub fn check(&self, model: &str, wire: &str) -> anyhow::Result<()> {
        self.reject(&[model, wire])
    }

    /// 內建端點的用戶端：`m1` 與 `moda/m1` 是同一個模型，兩種寫法都比對。
    pub fn check_builtin(&self, model: &str, wire: &str) -> anyhow::Result<()> {
        let bare = [model, wire].map(|name| name.strip_prefix("moda/").unwrap_or(name));
        let full = bare.map(|name| format!("moda/{name}"));
        self.reject(&[model, wire, bare[0], bare[1], &full[0], &full[1]])
    }

    fn reject(&self, names: &[&str]) -> anyhow::Result<()> {
        // 封鎖優先於允許（FR-175-06，any-true-denies）。
        if let Some(denied) = &self.denied {
            if let Some(name) = names.iter().find(|name| denied(name)) {
                return Err(anyhow::anyhow!("模型 '{name}' 被 deniedModels 封鎖，請求未送出。"));
            }
        }
        // 允許清單：以第一個名稱（邏輯模型名）為準，未在清單內則攔截請求。
        if let Some(allowed) = &self.allowed {
            if let Some(name) = names.first() {
                if !allowed(name) {
                    return Err(anyhow::anyhow!("模型 '{name}' 不在 availableModels 清單內，請求未送出。"));
                }
            }
        }
        Ok(())
    }
}
