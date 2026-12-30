//! D-217：補上缺少的工具結果。
//!
//! 每個 `tool_use` 都必須緊接著同 id 的 `tool_result`，否則端點可能拒絕請求。修正前的版本在中斷後，
//! 以及程序在工具執行中被強制結束時，會話檔會缺少結果。只在讀入記憶體時補，不改寫檔案。

use super::HistoryEntry;

const UNKNOWN: &str = "No result was recorded for this tool call because the session stopped before it finished. It is unknown whether the tool ran; it may have taken partial or full effect. Check the current state before retrying.";

/// 是否為 [`fill_missing_results`] 補上的結果；會話檔中沒有這一筆。
pub(super) fn is_filled(entry: &HistoryEntry) -> bool {
    matches!(entry, HistoryEntry::ToolResult { content, is_error: true, .. } if content == UNKNOWN)
}

/// `entries[at]` 的工具呼叫中，緊接其後沒有結果的 id（依呼叫順序），以及這些結果應插入的位置。
fn missing_after(entries: &[HistoryEntry], at: usize) -> (Vec<String>, usize) {
    let HistoryEntry::Assistant { tool_calls, .. } = &entries[at] else { return (Vec::new(), at + 1) };
    let mut missing: Vec<String> = tool_calls.iter().map(|c| c.id.clone()).collect();
    let mut end = at + 1;
    while let Some(HistoryEntry::ToolResult { tool_call_id, .. }) = entries.get(end) {
        if let Some(found) = missing.iter().position(|id| id == tool_call_id) {
            missing.remove(found);
        }
        end += 1;
    }
    (missing, end)
}

/// 最後一則 assistant 訊息中還沒有結果的工具呼叫。
pub(super) fn missing_in_last_group(entries: &[HistoryEntry]) -> Vec<String> {
    let last = entries.iter().rposition(|e| matches!(e, HistoryEntry::Assistant { .. }));
    last.map_or_else(Vec::new, |at| missing_after(entries, at).0)
}

/// 為每個缺少結果的工具呼叫補上一則結果；已完整的歷史原樣返回。
pub(super) fn fill_missing_results(entries: Vec<HistoryEntry>) -> Vec<HistoryEntry> {
    let mut filled = Vec::with_capacity(entries.len());
    let mut at = 0;
    while at < entries.len() {
        let (missing, end) = missing_after(&entries, at);
        filled.extend_from_slice(&entries[at..end]);
        filled.extend(missing.into_iter().map(|tool_call_id| HistoryEntry::ToolResult {
            tool_call_id,
            content: UNKNOWN.to_string(),
            is_error: true,
        }));
        at = end;
    }
    filled
}

#[cfg(test)]
mod tests;
