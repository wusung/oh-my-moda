//! 逐次請求的用量（REQ-081 FR-081-11、AC-081-13～15；D-279、D-324）。

use super::*;
use crate::history::HistoryToolCall;
use serde_json::json;

fn user(chars: usize) -> HistoryEntry {
    HistoryEntry::User { text: "x".repeat(chars) }
}

fn result(chars: usize) -> HistoryEntry {
    HistoryEntry::ToolResult { tool_call_id: "c1".into(), content: "r".repeat(chars), is_error: false }
}

fn reply(usage: Option<Usage>) -> HistoryEntry {
    HistoryEntry::Assistant { text: "y".repeat(40), usage, tool_calls: Vec::new(), thinking: Vec::new() }
}

fn reported() -> Option<Usage> {
    Some(Usage { input_tokens: 1500, output_tokens: 300, api_duration_ms: 7, ..Usage::default() })
}

/// 端點沒有回報時，紀錄裡只有耗時。
fn only_duration() -> Option<Usage> {
    Some(Usage { api_duration_ms: 1234, ..Usage::default() })
}

/// 每次請求的（輸入、輸出、是否估算）。
fn requests(entries: &[HistoryEntry]) -> Vec<(u64, u64, bool)> {
    history_requests(entries).iter().map(|r| (r.usage.input_tokens, r.usage.output_tokens, r.estimated)).collect()
}

#[test]
fn reported_requests_ignore_the_conversation_text() {
    let entries = [user(400), reply(reported()), result(9000), reply(reported())];
    assert_eq!(requests(&entries), [(1500, 300, false), (1500, 300, false)]);
}

#[test]
fn unreported_requests_are_estimated() {
    for missing in [None, only_duration()] {
        let entries = [user(400), reply(missing), result(800), reply(missing)];
        assert_eq!(requests(&entries), [(100, 10, true), (200, 10, true)]);
    }
}

/// 逐次判斷，不以整個會話判斷。
#[test]
fn each_request_is_judged_on_its_own() {
    let entries = [user(400), reply(reported()), user(800), reply(only_duration()), user(400), reply(reported())];
    assert_eq!(requests(&entries), [(1500, 300, false), (200, 10, true), (1500, 300, false)]);
}

#[test]
fn unanswered_input_is_estimated() {
    let entries = [user(400), reply(reported()), user(800)];
    assert_eq!(requests(&entries), [(1500, 300, false), (200, 0, true)]);
}

/// 只有快取讀取的回報也算有回報。
#[test]
fn cache_only_usage_counts_as_reported() {
    let cached = Usage { cache_read_input_tokens: 9, ..Usage::default() };
    let got = history_requests(&[user(400), reply(Some(cached))]);
    assert_eq!((got.len(), got[0].usage.cache_read_tokens, got[0].usage.input_tokens, got[0].estimated), (1, 9, 0, false));
}

#[test]
fn estimated_output_includes_tool_arguments() {
    let call = HistoryToolCall { id: "c1".into(), name: "Bash".into(), arguments: json!({"command": "x".repeat(400)}) };
    let entry = HistoryEntry::Assistant { text: String::new(), usage: None, tool_calls: vec![call], thinking: Vec::new() };
    assert_eq!(requests(&[entry]), [(0, 104, true)]);
}

#[test]
fn nothing_to_count() {
    let empty = HistoryEntry::Assistant { text: String::new(), usage: only_duration(), tool_calls: Vec::new(), thinking: Vec::new() };
    assert_eq!(requests(&[empty]), []);
    assert_eq!(requests(&[]), []);
}
