//! 送出模型請求前的把關（D-411）。每個供應商在組出請求內容前呼叫，複製出的用戶端共用同一個。

use std::sync::Arc;

/// 判斷單一名稱是否被封鎖；沒有設定時一律放行。
#[derive(Clone, Default)]
pub struct ModelGate(Option<Arc<dyn Fn(&str) -> bool + Send + Sync>>);

impl ModelGate {
    pub fn new(denied: impl Fn(&str) -> bool + Send + Sync + 'static) -> Self {
        Self(Some(Arc::new(denied)))
    }

    /// `model` 是用戶端的模型名稱，`wire` 是實際送出的 ID；兩者與去掉 `moda/` 後的名稱
    /// 任一被封鎖就回錯。
    pub fn check(&self, model: &str, wire: &str) -> anyhow::Result<()> {
        let Some(denied) = &self.0 else { return Ok(()) };
        let names = [model, wire];
        let bare = names.iter().filter_map(|name| name.strip_prefix("moda/"));
        match names.iter().copied().chain(bare).find(|name| denied(name)) {
            Some(name) => Err(anyhow::anyhow!("模型 '{name}' 被 deniedModels 封鎖，請求未送出。")),
            None => Ok(()),
        }
    }
}
