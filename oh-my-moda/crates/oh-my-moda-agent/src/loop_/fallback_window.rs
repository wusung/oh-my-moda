//! 摘要請求的備援模型：略過窗口比目前模型小的條目（REQ-310 FR-310-14、REQ-174 FR-174-12）。

use super::AgenticLoop;
use oh_my_moda_config::autocompact_window::ASSUMED_CONTEXT_WINDOW;
use oh_my_moda_model::traits::Model;

impl AgenticLoop {
    /// 移除窗口小於目前模型的條目，其餘順序不變。未知的窗口以 [`ASSUMED_CONTEXT_WINDOW`] 計算，與自動壓縮一致。
    /// 不能切換的條目保留，由呼叫端照常記為失敗。
    pub(super) async fn drop_smaller_windows(&self, chain: Vec<String>) -> Vec<String> {
        if chain.is_empty() {
            return chain;
        }
        let current = window_of(&*self.model).await;
        let mut kept = Vec::with_capacity(chain.len());
        for name in chain {
            let model = crate::model_access::switch(&self.model, &*self.settings, &name);
            let fits = match &model {
                Some(model) => window_of(&**model).await >= current,
                None => true,
            };
            if fits {
                kept.push(name);
            }
        }
        kept
    }
}

async fn window_of(model: &dyn Model) -> u64 {
    model.context_window().await.map_or(ASSUMED_CONTEXT_WINDOW, u64::from)
}
