//! 互動畫面的輸出次數：工具執行期間可能寫到終端的程式，印出後呼叫 [`note`]。
//!
//! 工具標頭的標記要在原位更新（REQ-315 FR-315-08），必須知道標頭印出之後有沒有其他輸出。

use std::sync::atomic::{AtomicU64, Ordering};

static PRINTED: AtomicU64 = AtomicU64::new(0);

/// 記下一次輸出，回傳目前的次數。
pub fn note() -> u64 {
    PRINTED.fetch_add(1, Ordering::SeqCst) + 1
}

/// 目前的次數。
pub fn count() -> u64 {
    PRINTED.load(Ordering::SeqCst)
}
