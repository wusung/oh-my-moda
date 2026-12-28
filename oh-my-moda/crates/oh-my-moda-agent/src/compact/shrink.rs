//! 摘要請求超限時丟掉最舊的完整回合（REQ-310 裁決 5、6）。

use crate::history::HistoryEntry;
use std::ops::Range;

/// 回傳要丟掉的範圍：開頭若是先前壓縮的摘要（`Injected`），保留它，從第一個 `User` 回合開始丟，
/// 丟到第二個回合起點為止。只在 `User` 項目處切割，工具呼叫與結果不會被拆開。
/// 沒有可丟的回合 → `None`。
pub fn drop_oldest_turn(entries: &[HistoryEntry]) -> Option<Range<usize>> {
    let pinned = usize::from(matches!(entries.first(), Some(HistoryEntry::Injected { .. })));
    let is_user = |i: usize| matches!(entries[i], HistoryEntry::User { .. });
    let first_user = (pinned..entries.len()).find(|&i| is_user(i))?;
    let end = (first_user + 1..entries.len()).find(|&i| is_user(i) && !is_user(i - 1))?;
    Some(pinned..end)
}
