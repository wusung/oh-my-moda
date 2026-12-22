use super::*;
use crate::history::HistoryToolCall;

fn assistant(n: usize) -> HistoryEntry {
    let tool_calls = (0..n)
        .map(|i| HistoryToolCall { id: format!("t{i}"), name: "Bash".into(), arguments: serde_json::json!({}) })
        .collect();
    HistoryEntry::Assistant { thinking: Vec::new(), text: "ok".into(), usage: None, tool_calls }
}

#[test]
fn count_tool_calls_sums_assistant_entries() {
    let entries = vec![HistoryEntry::User { text: "hi".into() }, assistant(2), assistant(1)];
    assert_eq!(count_tool_calls(&entries), 3);
}

#[test]
fn stall_after_three_rounds_without_tool_use() {
    // AC-091-04：連續多回合無 tool use → 停止迴圈並警告，goal 仍保留。
    let mut g = GoalState { condition: "c".into(), ..GoalState::default() };
    assert!(!note_round(&mut g, Some(2)));
    assert!(!note_round(&mut g, Some(2)));
    assert!(!note_round(&mut g, Some(2)));
    assert!(note_round(&mut g, Some(2)));
    assert_eq!(g.idle_rounds, 0);
    assert!(g.is_active());
}

#[test]
fn tool_use_resets_idle_counter() {
    let mut g = GoalState::default();
    note_round(&mut g, Some(1));
    note_round(&mut g, Some(1));
    assert_eq!(g.idle_rounds, 1);
    assert!(!note_round(&mut g, Some(4)));
    assert_eq!(g.idle_rounds, 0);
    assert!(!note_round(&mut g, None));
}
