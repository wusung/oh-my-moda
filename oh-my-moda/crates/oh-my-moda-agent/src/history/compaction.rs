//! 對話壓縮的位置（D-243）：壓縮後到下一次回應前，先前回報的用量已不代表目前的上下文。
//!
//! 只存在記憶體；恢復的會話以紀錄中最後一次回應計算。

use super::HistoryRecorder;
use std::sync::atomic::Ordering;

impl HistoryRecorder {
    /// 對話已壓縮（自動壓縮，以及之後的 `/compact`）時呼叫。
    pub fn mark_compacted(&self) {
        self.compacted_at.store(self.snapshot().len(), Ordering::SeqCst);
    }

    /// 最近一次壓縮時的紀錄筆數；沒有壓縮過為 0。
    pub fn compacted_at(&self) -> usize {
        self.compacted_at.load(Ordering::SeqCst)
    }
}
