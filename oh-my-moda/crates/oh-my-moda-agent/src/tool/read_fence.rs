//! 讀取工具列舉結果的圍欄（REQ-172 FR-172-22）：判斷邏輯在 `oh_my_moda_config::block`，
//! 這裡只把本次呼叫的圍欄帶進工具。沒有圍欄（未設 blockReads）時一律放行。
//!
//! `blocking::run` 會把同步讀檔移到阻塞執行緒；tokio `task_local` 不會跨執行緒，
//! 因此 `enter_blocking` 把圍欄還原到本執行緒的 `BLOCKING_FENCE`，讓 `allows`
//! 在阻塞執行緒內仍能判斷。

use std::cell::RefCell;
use std::future::Future;
use std::path::Path;

use oh_my_moda_config::block::Fence;

tokio::task_local! {
    static FENCE: Option<Fence>;
}

/// 在阻塞執行緒內生效的圍欄（thread_local，每個執行緒獨立，由 `enter_blocking` 設定）。
std::thread_local! {
    static BLOCKING_FENCE: RefCell<Option<Fence>> = RefCell::new(None);
}

/// 在 `fence` 生效的範圍內執行工具。
pub async fn scope<F: Future>(fence: Option<Fence>, call: F) -> F::Output {
    FENCE.scope(fence, call).await
}

/// 取得當前 async 語境的圍欄（沒有時為 `None`，表示不限制）。
pub fn current() -> Option<Fence> {
    FENCE.try_with(|f| f.clone()).ok().flatten()
}

/// 列舉到的 `path` 可否出現在結果中。
pub fn allows(path: &Path) -> bool {
    // 阻塞執行緒內以同步還原的圍欄優先；否則用 async 語境的 task_local。
    if let Some(fence) = BLOCKING_FENCE.with(|c| c.borrow().clone()) {
        return fence.allows(path);
    }
    FENCE.try_with(|f| f.as_ref().is_none_or(|f| f.allows(path))).unwrap_or(true)
}

/// 將 `fence` 還原到本執行緒，供 `blocking::run` 在阻塞執行緒內使用；
/// guard Drop 時清除，避免執行緒池殘留。
pub(super) fn enter_blocking(fence: Option<Fence>) -> BlockingFenceGuard {
    BLOCKING_FENCE.with(|c| *c.borrow_mut() = fence);
    BlockingFenceGuard
}

pub(super) struct BlockingFenceGuard;
impl Drop for BlockingFenceGuard {
    fn drop(&mut self) {
        BLOCKING_FENCE.with(|c| *c.borrow_mut() = None);
    }
}
