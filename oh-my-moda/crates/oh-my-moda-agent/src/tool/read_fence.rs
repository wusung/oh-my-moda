//! 讀取工具列舉結果的圍欄（REQ-172 FR-172-22）：判斷邏輯在 `oh_my_moda_config::block`，
//! 這裡只把本次呼叫的圍欄帶進工具。沒有圍欄（未設 blockReads）時一律放行。

use oh_my_moda_config::block::Fence;
use std::future::Future;
use std::path::Path;

tokio::task_local! {
    static FENCE: Option<Fence>;
}

/// 在 `fence` 生效的範圍內執行工具。
pub async fn scope<F: Future>(fence: Option<Fence>, call: F) -> F::Output {
    FENCE.scope(fence, call).await
}

/// 列舉到的 `path` 可否出現在結果中。
pub fn allows(path: &Path) -> bool {
    FENCE.try_with(|f| f.as_ref().is_none_or(|f| f.allows(path))).unwrap_or(true)
}
