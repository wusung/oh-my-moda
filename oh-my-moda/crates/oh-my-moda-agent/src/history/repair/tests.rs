use super::*;
use crate::history::HistoryToolCall;

fn calls(ids: &[&str]) -> HistoryEntry {
    let call = |id: &&str| HistoryToolCall { id: id.to_string(), name: "bash".into(), arguments: serde_json::json!({}) };
    HistoryEntry::Assistant { text: String::new(), usage: None, tool_calls: ids.iter().map(call).collect(), thinking: Vec::new() }
}

fn result(id: &str) -> HistoryEntry {
    HistoryEntry::ToolResult { tool_call_id: id.into(), content: "ok".into(), is_error: false }
}

fn user() -> HistoryEntry {
    HistoryEntry::User { text: "u".into() }
}

/// 每筆的簡寫：`u`、`c`（呼叫）、`<id>`（原結果）、`<id>?`（補上的結果）。
fn shape(entries: &[HistoryEntry]) -> String {
    let short = |e: &HistoryEntry| match e {
        HistoryEntry::Assistant { .. } => "c".to_string(),
        HistoryEntry::ToolResult { tool_call_id, content, is_error } => {
            assert_eq!(*is_error, content == UNKNOWN);
            format!("{tool_call_id}{}", if *is_error { "?" } else { "" })
        }
        _ => "u".to_string(),
    };
    entries.iter().map(short).collect::<Vec<_>>().join(" ")
}

#[test]
fn fills_each_group_right_after_its_calls() {
    let old = vec![user(), calls(&["1", "2", "3"]), result("1"), user(), calls(&["4"]), user(), calls(&["5"]), result("5")];
    let filled = fill_missing_results(old);
    assert_eq!(shape(&filled), "u c 1 2? 3? u c 4? u c 5");
    assert_eq!(fill_missing_results(filled.clone()), filled, "已完整時不再補");
}

/// 有些 OpenAI 相容端點不給 id：同 id 的呼叫各要一個結果。
#[test]
fn repeated_ids_need_one_result_each() {
    assert_eq!(shape(&fill_missing_results(vec![calls(&["", ""]), result("")])), "c  ?");
}
