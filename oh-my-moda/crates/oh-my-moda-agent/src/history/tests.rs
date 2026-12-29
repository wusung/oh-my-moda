use super::*;

fn user(text: &str) -> HistoryEntry {
    HistoryEntry::User {
        text: text.to_string(),
    }
}

fn assistant(text: &str) -> HistoryEntry {
    HistoryEntry::Assistant {
        thinking: Vec::new(), text: text.to_string(),
        usage: None,
        tool_calls: Vec::new(),
    }
}

fn tool_result(id: &str, content: &str) -> HistoryEntry {
    HistoryEntry::ToolResult {
        tool_call_id: id.to_string(),
        content: content.to_string(),
        is_error: false,
    }
}

fn assistant_with_tool(id: &str) -> HistoryEntry {
    HistoryEntry::Assistant {
        thinking: Vec::new(), text: String::new(),
        usage: None,
        tool_calls: vec![HistoryToolCall {
            id: id.to_string(),
            name: "Bash".to_string(),
            arguments: serde_json::json!({"command": "ls"}),
        }],
    }
}

#[test]
fn estimate_tokens_non_empty() {
    assert_eq!(estimate_tokens(""), 0);
    assert_eq!(estimate_tokens("abcd"), 1);
    assert_eq!(estimate_tokens("abcde"), 2);
}

#[test]
fn budget_env_resolution() {
    // Single test: these cases mutate the shared OMMD_HISTORY_BUDGET env var,
    // so they must not run concurrently with each other.
    // SAFETY: single-threaded access to this variable within this test; no other
    // test in this binary reads or writes OMMD_HISTORY_BUDGET.
    unsafe {
        std::env::set_var("OMMD_HISTORY_BUDGET", "0");
        assert_eq!(resolve_history_budget(), u64::MAX);
        std::env::set_var("OMMD_HISTORY_BUDGET", "not-a-number");
        assert_eq!(resolve_history_budget(), default_history_budget());
        std::env::set_var("OMMD_HISTORY_BUDGET", "1234");
        assert_eq!(resolve_history_budget(), 1234);
        std::env::remove_var("OMMD_HISTORY_BUDGET");
    }
    assert_eq!(resolve_history_budget(), default_history_budget());
}

#[test]
fn default_budget_is_min_half_context_and_32k() {
    assert_eq!(default_history_budget(), 32_000);
    assert_eq!(DEFAULT_CONTEXT_WINDOW / 2, 64_000);
}

#[test]
fn truncate_keeps_everything_when_under_budget() {
    let entries = vec![user("hello"), assistant("hi")];
    let out = truncate_to_budget(&entries, 10_000);
    assert_eq!(out.kept, entries);
    assert!(!out.truncated);
    assert_eq!(out.dropped_messages, 0);
}

#[test]
fn truncate_drops_oldest_whole_turns() {
    // turn 1: user + assistant (large), turn 2: user + assistant
    let big = "x".repeat(400); // ~100 tokens
    let entries = vec![
        user(&big),
        assistant(&big),
        user("second"),
        assistant("answer"),
    ];
    let turn1 = entry_tokens(&entries[0]) + entry_tokens(&entries[1]);
    let budget = turn1 + entry_tokens(&entries[2]); // fits turn1 partially; keep only turn 2
    let out = truncate_to_budget(&entries, budget);
    assert!(out.truncated);
    assert_eq!(out.kept, entries[2..].to_vec());
    assert!(matches!(out.kept[0], HistoryEntry::User { .. }));
}

#[test]
fn truncate_never_splits_tool_group() {
    let big = "y".repeat(10_000); // ~2500 tokens
    let entries = vec![
        user(&big),
        assistant_with_tool("call_1"),
        tool_result("call_1", &big),
        user("next"),
        assistant("done"),
    ];
    // Budget only fits the last turn.
    let last = entry_tokens(&entries[3]) + entry_tokens(&entries[4]);
    let out = truncate_to_budget(&entries, last);
    assert_eq!(out.kept, entries[3..].to_vec());
    // No orphan tool_result without its tool_use.
    let has_tool_result = out.kept.iter().any(|e| matches!(e, HistoryEntry::ToolResult { .. }));
    let has_tool_call = out.kept.iter().any(|e| matches!(e, HistoryEntry::Assistant { tool_calls, .. } if !tool_calls.is_empty()));
    assert_eq!(has_tool_result, has_tool_call);
}

#[test]
fn truncate_kept_always_starts_with_user_or_empty() {
    let entries = vec![assistant("orphan assistant"), user("real user")];
    let out = truncate_to_budget(&entries, 1);
    assert!(out.kept.iter().all(|e| matches!(e, HistoryEntry::User { .. } | HistoryEntry::Assistant { .. })));
    assert!(out.kept.is_empty() || matches!(out.kept[0], HistoryEntry::User { .. }));
}

#[test]
fn truncate_keeps_newest_turn_even_if_over_budget() {
    let big = "z".repeat(400_000); // ~100k tokens
    let entries = vec![user("small"), assistant("small"), user(&big)];
    let out = truncate_to_budget(&entries, 10);
    assert_eq!(out.kept, vec![entries[2].clone()]);
}

#[test]
fn history_roundtrip_through_recorder() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("abc.messages.jsonl");
    let rec = HistoryRecorder::open(path.clone(), Vec::new());
    rec.record(user("hello"));
    rec.record(assistant_with_tool("c1"));
    rec.record(tool_result("c1", "ok"));
    let back = read_history(&path).unwrap();
    assert_eq!(back.len(), 3);
    assert_eq!(back[0], user("hello"));
    assert!(matches!(&back[2], HistoryEntry::ToolResult { tool_call_id, .. } if tool_call_id == "c1"));
}

#[test]
fn read_history_skips_corrupt_lines() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("m.messages.jsonl");
    std::fs::write(&path, "{\"type\":\"user\",\"text\":\"ok\"}\nnot-json\n").unwrap();
    let back = read_history(&path).unwrap();
    assert_eq!(back, vec![user("ok")]);
}

#[test]
fn read_history_missing_file_is_empty() {
    let dir = tempfile::tempdir().unwrap();
    let back = read_history(&dir.path().join("nope.messages.jsonl")).unwrap();
    assert!(back.is_empty());
}

#[test]
fn marker_has_prefix() {
    let g = truncation_marker(3, 123);
    assert!(g.text.starts_with(TRUNCATION_MARKER_PREFIX));
    assert!(g.tool_calls.is_empty());
}

#[test]
fn format_unix_utc_known_date() {
    // 1970-01-02 00:00:00 UTC == 86400
    assert_eq!(format_unix_utc(86_400), "1970-01-02 00:00:00 UTC");
    // 2026-12-05 00:00:00 UTC
    assert_eq!(format_unix_utc(1_796_428_800), "2026-12-05 00:00:00 UTC");
}

/// FR-172-23：錯誤標記隨紀錄保存；舊紀錄沒有欄位時視為未標記。
#[test]
fn tool_result_error_flag_round_trips() {
    let entry = |is_error| HistoryEntry::ToolResult { tool_call_id: "c1".into(), content: "x".into(), is_error };
    let failed = serde_json::to_string(&entry(true)).unwrap();
    assert!(failed.contains(r#""is_error":true"#), "{failed}");
    let back: HistoryEntry = serde_json::from_str(&failed).unwrap();
    assert_eq!(back.to_generation().text, "\u{0}TOOL_CALL_ERROR:c1\nx");
    let old: HistoryEntry = serde_json::from_str(r#"{"type":"tool_result","tool_call_id":"c1","content":"x"}"#).unwrap();
    assert_eq!(old, entry(false));
    assert_eq!(old.to_generation().text, "\u{0}TOOL_CALL_ID:c1\nx");
}

/// D-198：一起送出的多則訊息屬於同一個回合，截斷時不拆開。
#[test]
fn messages_sent_together_are_dropped_or_kept_together() {
    let long = "x".repeat(400);
    let entries = vec![user(&long), assistant("a"), user(&long), user("m2"), assistant("b")];
    let kept = truncate_to_budget(&entries, 60).kept;
    assert_eq!(kept, entries[2..]);
}

#[test]
fn in_memory_recorder_keeps_conversation_and_writes_nothing() {
    // D-316：不保存的會話只在記憶體保留對話；沒有會話檔路徑，寫檔與壓縮都不碰磁碟。
    let rec = HistoryRecorder::in_memory();
    rec.record(user("u1"));
    rec.record(assistant("a1"));
    rec.record_raw(&serde_json::json!({"type": "goal"}));
    assert_eq!(rec.full_snapshot().len(), 2);
    assert!(rec.transcript_path().is_none());
    assert!(rec.commit_compaction("S".to_string(), serde_json::json!({"type": "system"})).is_ok());
    assert_eq!(rec.compaction_state().summary.as_deref(), Some("S"));
    let snap = rec.snapshot();
    assert!(matches!(snap.first(), Some(HistoryEntry::Injected { .. })), "{snap:?}");
    assert_eq!(snap.len(), 1, "壓縮後只剩摘要：{snap:?}");
}
