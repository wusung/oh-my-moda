//! 恢復會話後要在畫面重播的內容（REQ-010 FR-010-15～18、23；SA-335）。
//!
//! 只決定顯示哪些內容，不印出；送給模型的歷史另外計算，互不影響。

use super::{repair, HistoryEntry};
use crate::loop_::MID_TURN_NOTE;
use crate::tool::skill::CONTENT_PREFIX;

/// 最多重播幾筆訊息紀錄；使用者、助手、工具結果各算一筆。
const LIMIT: usize = 200;

/// 重播的一段。
#[derive(Debug, Clone, PartialEq)]
pub enum Item<'a> {
    User(&'a str),
    Assistant(&'a str),
    /// `result` 為（內容, 是否有錯誤標記）；`None` 表示紀錄中沒有結果。
    Tool { name: &'a str, args: &'a serde_json::Value, result: Option<(&'a str, bool)> },
}

/// `entries[start..]` 最後 [`LIMIT`] 筆的內容，依時間序。`start` 為最後一個壓縮點保留的起點。
/// 開頭的工具結果若對應的呼叫不在範圍內就略過；系統代送的文字與 thinking 不顯示。
pub fn items(entries: &[HistoryEntry], start: usize) -> Vec<Item<'_>> {
    let entries = &entries[start.min(entries.len())..];
    let mut out = Vec::new();
    for (at, entry) in entries.iter().enumerate().skip(first_shown(entries)) {
        match entry {
            HistoryEntry::User { text } => out.push(Item::User(typed(text))),
            HistoryEntry::Assistant { text, tool_calls, .. } => {
                if !text.trim().is_empty() {
                    out.push(Item::Assistant(text));
                }
                let mut results = results_after(entries, at);
                out.extend(tool_calls.iter().map(|call| {
                    let found = results.iter().position(|(id, ..)| *id == call.id);
                    let result = found.map(|i| results.remove(i)).map(|(_, content, is_error)| (content, is_error));
                    Item::Tool { name: &call.name, args: &call.arguments, result }
                }));
            }
            HistoryEntry::ToolResult { .. } | HistoryEntry::Injected { .. } => {}
        }
    }
    out
}

/// 最後 [`LIMIT`] 筆訊息紀錄的第一筆；讀入時補上的結果不在會話檔中，不計。
fn first_shown(entries: &[HistoryEntry]) -> usize {
    let counted = |e: &HistoryEntry| !matches!(e, HistoryEntry::Injected { .. }) && !repair::is_filled(e);
    entries.iter().enumerate().rev().filter(|(_, e)| counted(e)).nth(LIMIT - 1).map_or(0, |(at, _)| at)
}

/// `entries[at]` 之後、下一則訊息之前的工具結果：（id, 內容, 錯誤標記）。
fn results_after(entries: &[HistoryEntry], at: usize) -> Vec<(&str, &str, bool)> {
    let group = entries[at + 1..]
        .iter()
        .take_while(|e| matches!(e, HistoryEntry::ToolResult { .. } | HistoryEntry::Injected { .. }));
    group
        .filter(|e| !repair::is_filled(e))
        .filter_map(|e| match e {
            HistoryEntry::ToolResult { tool_call_id, content, is_error } => {
                Some((tool_call_id.as_str(), content.as_str(), *is_error))
            }
            _ => None,
        })
        .collect()
}

/// 使用者訊息中使用者自己輸入的部分：去掉工作中送來的說明；`/技能` 展開的內文只留第一行
/// （紀錄中沒有原本輸入的命令）。
fn typed(text: &str) -> &str {
    if text.starts_with(CONTENT_PREFIX) {
        return text.lines().next().unwrap_or_default();
    }
    text.strip_prefix(MID_TURN_NOTE).map_or(text, |rest| rest.trim_start_matches('\n'))
}

#[cfg(test)]
mod tests;
