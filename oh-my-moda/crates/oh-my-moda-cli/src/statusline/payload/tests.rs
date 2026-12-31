//! D-243（REQ-076 FR-076-08）：最近一次回應的選取與估算。整體行為見 `tests/d243_statusline_context.rs`。

use super::*;
use oh_my_moda_agent::history::HistoryToolCall;

fn user(chars: usize) -> HistoryEntry {
    HistoryEntry::User { text: "x".repeat(chars) }
}

fn reply(usage: Option<Usage>) -> HistoryEntry {
    HistoryEntry::Assistant { text: "x".repeat(40), usage, tool_calls: Vec::new(), thinking: Vec::new() }
}

fn reported(input_tokens: u64) -> Option<Usage> {
    Some(Usage { input_tokens, cache_read_input_tokens: 500, output_tokens: 20, ..Usage::default() })
}

fn totals(entries: &[HistoryEntry], compacted_at: usize) -> Option<(u64, u64)> {
    last_reply(entries, compacted_at).map(|u| (u.total_input_tokens(), u.output_tokens))
}

#[test]
fn latest_reply_wins() {
    let entries = [user(4), reply(reported(1000)), user(4), reply(reported(2000)), user(4)];
    assert_eq!(totals(&entries, 0), Some((2500, 20)));
    assert_eq!(totals(&entries[..1], 0), None);
}

#[test]
fn replies_before_compaction_do_not_count() {
    let entries = [user(4), reply(reported(1000)), user(4), reply(reported(300))];
    assert_eq!(totals(&entries[..3], 2), None);
    assert_eq!(totals(&entries, 2), Some((800, 20)));
}

/// 估算：400 字元的訊息為 104，40 字元的回覆為 14。
#[test]
fn unreported_usage_is_estimated_from_the_conversation() {
    for missing in [None, Some(Usage::default())] {
        assert_eq!(totals(&[user(400), reply(missing)], 0), Some((104, 14)));
        assert_eq!(totals(&[user(400), reply(missing), user(400), reply(missing)], 0), Some((222, 14)));
    }
}

/// 被中斷的回覆沒有用量：接續前一次回報的大小，不會突然變小。
#[test]
fn estimate_continues_from_the_last_reported_usage() {
    let entries = [user(400), reply(reported(90_000)), user(400), reply(None)];
    assert_eq!(totals(&entries, 0), Some((90_000 + 500 + 20 + 104, 14)));
}

/// D-090：edit/write ToolResult 的 lines_added/lines_removed 累計進會話行數；
/// 非 edit/write 工具與錯誤結果不計入。
#[test]
fn count_history_counts_edit_write_line_changes() {
    let mut snap = Snapshot::default();
    let entries = [
        HistoryEntry::Assistant {
            text: "".into(),
            usage: None,
            tool_calls: vec![
                HistoryToolCall {
                    id: "c1".into(),
                    name: "edit".into(),
                    arguments: json!({}),
                },
                HistoryToolCall {
                    id: "c2".into(),
                    name: "write".into(),
                    arguments: json!({}),
                },
            ],
            thinking: vec![],
        },
        HistoryEntry::ToolResult {
            tool_call_id: "c1".into(),
            content: r#"{"success":true,"lines_added":3,"lines_removed":2}"#.into(),
            is_error: false,
        },
        HistoryEntry::ToolResult {
            tool_call_id: "c2".into(),
            content: r#"{"success":true,"lines_added":10,"lines_removed":0}"#.into(),
            is_error: false,
        },
        // 非 edit/write 工具的行數不計入。
        HistoryEntry::Assistant {
            text: "".into(),
            usage: None,
            tool_calls: vec![HistoryToolCall {
                id: "c3".into(),
                name: "bash".into(),
                arguments: json!({}),
            }],
            thinking: vec![],
        },
        HistoryEntry::ToolResult {
            tool_call_id: "c3".into(),
            content: r#"{"success":true,"lines_added":999,"lines_removed":999}"#.into(),
            is_error: false,
        },
        // 錯誤結果不計入。
        HistoryEntry::Assistant {
            text: "".into(),
            usage: None,
            tool_calls: vec![HistoryToolCall {
                id: "c4".into(),
                name: "edit".into(),
                arguments: json!({}),
            }],
            thinking: vec![],
        },
        HistoryEntry::ToolResult {
            tool_call_id: "c4".into(),
            content: r#"{"success":true,"lines_added":5,"lines_removed":5}"#.into(),
            is_error: true,
        },
    ];
    snap.count_history(&entries);
    assert_eq!(snap.total_lines_added, 3 + 10);
    assert_eq!(snap.total_lines_removed, 2 + 0);
}
