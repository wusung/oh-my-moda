use super::*;
use crate::history::HistoryToolCall;
use serde_json::Value;

fn user(text: &str) -> HistoryEntry {
    HistoryEntry::User { text: text.into() }
}

fn assistant(text: &str, calls: &[&str]) -> HistoryEntry {
    let call = |id: &&str| HistoryToolCall { id: id.to_string(), name: "bash".into(), arguments: Value::Null };
    HistoryEntry::Assistant {
        text: text.into(),
        usage: None,
        tool_calls: calls.iter().map(call).collect(),
        thinking: Vec::new(),
    }
}

fn result(id: &str, content: &str, is_error: bool) -> HistoryEntry {
    HistoryEntry::ToolResult { tool_call_id: id.into(), content: content.into(), is_error }
}

fn tool(result: Option<(&'static str, bool)>) -> Item<'static> {
    Item::Tool { name: "bash", args: &Value::Null, result }
}

#[test]
fn results_follow_their_calls_and_injected_text_is_hidden() {
    let entries = [
        user("ask"),
        assistant("working", &["a", "b", "c"]),
        result("b", "B", true),
        HistoryEntry::Injected { text: "context".into() },
        result("a", "A", false),
        assistant("", &[]),
        HistoryEntry::Injected { text: "note".into() },
        assistant("done", &[]),
    ];
    let expected = [
        Item::User("ask"),
        Item::Assistant("working"),
        tool(Some(("A", false))),
        tool(Some(("B", true))),
        tool(None),
        Item::Assistant("done"),
    ];
    assert_eq!(items(&entries, 0), expected);
}

/// 讀入時補上的結果當作沒有結果；同樣文字但沒有錯誤標記的真實結果照常顯示。
#[test]
fn filled_results_count_as_missing() {
    let filled = repair::fill_missing_results(vec![user("ask"), assistant("", &["a"])]);
    assert_eq!(filled.len(), 3);
    assert_eq!(items(&filled, 0), [Item::User("ask"), tool(None)]);
    let HistoryEntry::ToolResult { content, .. } = &filled[2] else { panic!("{filled:?}") };
    let real = [assistant("", &["a"]), result("a", content, false)];
    assert!(matches!(items(&real, 0)[..], [Item::Tool { result: Some((_, false)), .. }]));
}

#[test]
fn only_the_last_records_are_shown() {
    let turns = |n: usize| -> Vec<HistoryEntry> {
        (0..n).flat_map(|_| [user("q"), HistoryEntry::Injected { text: "x".into() }, assistant("r", &[])]).collect()
    };
    assert_eq!(items(&turns(LIMIT / 2), 0).len(), LIMIT);
    assert_eq!(items(&turns(LIMIT), 0).len(), LIMIT);
    // 範圍的第一筆是工具結果：呼叫在範圍外，結果不顯示。
    let mut entries = vec![user("old"), assistant("", &["a"]), result("a", "orphan", false), assistant("after", &[])];
    entries.extend(turns(LIMIT / 2 - 1));
    let shown = items(&entries, 0);
    assert_eq!((shown.len(), &shown[0]), (LIMIT - 1, &Item::Assistant("after")));
}

#[test]
fn starts_at_the_compaction_point() {
    let entries = [user("old"), assistant("kept", &[]), user("new")];
    assert_eq!(items(&entries, 1), [Item::Assistant("kept"), Item::User("new")]);
    assert_eq!(items(&entries, 9), []);
}

#[test]
fn only_what_the_user_typed_is_shown() {
    let mid_turn = format!("{MID_TURN_NOTE}\nalso this\nand that");
    let skill = format!("{CONTENT_PREFIX}/skills/deploy\n\nlong instructions");
    let entries = [user(&mid_turn), user(&skill), user("plain\ntext")];
    let first_line = format!("{CONTENT_PREFIX}/skills/deploy");
    assert_eq!(items(&entries, 0), [Item::User("also this\nand that"), Item::User(&first_line), Item::User("plain\ntext")]);
}
