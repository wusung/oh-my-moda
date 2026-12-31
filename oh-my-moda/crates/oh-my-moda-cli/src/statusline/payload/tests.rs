//! D-243（REQ-076 FR-076-08）：最近一次回應的選取與估算。整體行為見 `tests/d243_statusline_context.rs`。

use super::*;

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

/// D-090：cost.total_lines_added / total_lines_removed 直接來自 Snapshot（會話檔
/// `line_changes` 行累計，不送模型），不再從 edit/write ToolResult 讀取。
#[test]
fn cost_total_lines_comes_from_snapshot() {
    let snap = Snapshot {
        total_lines_added: 13,
        total_lines_removed: 2,
        ..Default::default()
    };
    let info = SessionInfo::new(None, "0.0.0-test", None);
    let (pricing, _warnings) = oh_my_moda_config::model_pricing::load_managed();
    let payload = build_payload(&info, &snap, &pricing);
    assert_eq!(payload["cost"]["total_lines_added"].as_u64(), Some(13));
    assert_eq!(payload["cost"]["total_lines_removed"].as_u64(), Some(2));
}
