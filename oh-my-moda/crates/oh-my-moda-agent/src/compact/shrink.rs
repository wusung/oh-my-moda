//! 摘要請求超限時丟掉最舊的完整回合（REQ-310 裁決 5）。

use crate::history::HistoryEntry;

/// 回傳第二個回合的起點（丟掉 `[..n]`）；只有一個回合或沒有回合 → `None`。
/// 只在 `User` 項目處切割，因此工具呼叫與結果不會被拆開。
pub fn drop_oldest_turn(entries: &[HistoryEntry]) -> Option<usize> {
    entries
        .iter()
        .enumerate()
        .skip(1)
        .find(|(i, e)| matches!(e, HistoryEntry::User { .. }) && !matches!(entries[i - 1], HistoryEntry::User { .. }))
        .map(|(i, _)| i)
}
