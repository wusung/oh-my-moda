use crate::history::{truncate_to_budget, HistoryEntry};

fn user(text: &str) -> HistoryEntry {
    HistoryEntry::User {
        text: text.to_string(),
    }
}

fn assistant(text: &str) -> HistoryEntry {
    HistoryEntry::Assistant {
        thinking: Vec::new(),
        text: text.to_string(),
        usage: None,
        tool_calls: Vec::new(),
    }
}

/// 一個 turn = user + assistant，約 40 chars → 10 tokens + 8 overhead = 18 tokens。
fn turn_entries(n: usize) -> Vec<HistoryEntry> {
    (0..n)
        .flat_map(|i| [user(&format!("user {i}")), assistant(&format!("reply {i}"))])
        .collect()
}

#[test]
fn truncate_drops_oldest_whole_turns() {
    // 預算 50，每個 turn 約 18 tokens。10 個 turn = 180 > 50，應截斷舊的 turn。
    let entries = turn_entries(10);
    let outcome = truncate_to_budget(&entries, 50);
    assert!(outcome.truncated);
    assert!(outcome.dropped_messages > 0);
    assert!(outcome.dropped_tokens > 0);
    // 最新的 turn 應保留。
    assert!(outcome
        .kept
        .iter()
        .any(|e| matches!(e, HistoryEntry::User { text } if text == "user 9")));
    assert!(outcome
        .kept
        .iter()
        .any(|e| matches!(e, HistoryEntry::Assistant { text, .. } if text == "reply 9")));
}

#[test]
fn truncate_keeps_everything_when_under_budget() {
    let entries = turn_entries(2);
    let outcome = truncate_to_budget(&entries, 10_000);
    assert!(!outcome.truncated);
    assert_eq!(outcome.dropped_messages, 0);
    assert_eq!(outcome.dropped_tokens, 0);
    assert_eq!(outcome.kept.len(), 4);
}

#[test]
fn truncate_outcome_has_dropped_counts() {
    let entries = turn_entries(20);
    let outcome = truncate_to_budget(&entries, 100);
    assert!(outcome.truncated);
    assert!(outcome.dropped_messages > 0);
    assert!(outcome.dropped_tokens > 0);
    assert!(outcome.dropped_messages + outcome.kept.len() <= entries.len());
    assert!(outcome.kept.len() > 0, "至少保留最新 turn");
}
