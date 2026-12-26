//! 對話壓縮的位置（D-243）：壓縮後到下一次回應前，先前回報的用量已不代表目前的上下文。
//!
//! 只存在記憶體；恢復的會話以紀錄中最後一次回應計算。

use super::{HistoryEntry, HistoryRecorder, entry_tokens};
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

    /// 手動壓縮對話歷史（`/compact`）：將較老的紀錄摘要為一條，
    /// 保留最近的四分之一（至少一條），然後標記壓縮位置。
    pub fn compact_history(&self) {
        let entries = self.snapshot();
        let compressed = compress_entries(&entries);
        if let Ok(mut guard) = self.entries.lock() {
            *guard = compressed;
        }
        self.mark_compacted();
    }
}

/// 將較老的紀錄摘要為一條，保留最近的四分之一（至少一條）。
fn compress_entries(entries: &[HistoryEntry]) -> Vec<HistoryEntry> {
    if entries.is_empty() {
        return Vec::new();
    }
    let keep = (entries.len() / 4).max(1);
    if keep >= entries.len() {
        return entries.to_vec();
    }
    let split = entries.len() - keep;
    let older = &entries[..split];
    let recent = &entries[split..];
    let older_tokens: u64 = older.iter().map(entry_tokens).sum();
    let summary = format!(
        "[context compressed: {} older message(s) (~{} tokens) summarized]",
        older.len(),
        older_tokens
    );
    let mut result = Vec::with_capacity(recent.len() + 1);
    // Injected：系統代為送出的文字，不算使用者輸入，也不開新回合。
    result.push(HistoryEntry::Injected { text: summary });
    result.extend(recent.iter().cloned());
    result
}
