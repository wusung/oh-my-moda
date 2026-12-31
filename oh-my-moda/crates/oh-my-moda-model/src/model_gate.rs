//! 送出模型請求前的把關（D-411）。每個供應商在組出請求內容前呼叫，複製出的用戶端共用同一個。

use std::sync::Arc;

/// 判斷單一名稱是否被封鎖；沒有設定時一律放行。
#[derive(Clone, Default)]
pub struct ModelGate(Option<Arc<dyn Fn(&str) -> bool + Send + Sync>>);

impl ModelGate {
    pub fn new(denied: impl Fn(&str) -> bool + Send + Sync + 'static) -> Self {
        Self(Some(Arc::new(denied)))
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
        let Some(denied) = &self.0 else { return Ok(()) };
        match names.iter().find(|name| denied(name)) {
            Some(name) => Err(anyhow::anyhow!("模型 '{name}' 被 deniedModels 封鎖，請求未送出。")),
            None => Ok(()),
        }
    }
}
