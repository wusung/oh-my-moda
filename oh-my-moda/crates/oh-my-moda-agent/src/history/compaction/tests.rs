use super::*;
use crate::history::{HistoryEntry, HistoryRecorder};
use oh_my_moda_model::traits::Usage;

fn user(t: &str) -> HistoryEntry {
    HistoryEntry::User { text: t.to_string() }
}

fn usage(n: u64) -> Usage {
    Usage { input_tokens: n, cache_creation_input_tokens: 0, cache_read_input_tokens: 0, output_tokens: 1, api_duration_ms: 0, stop_reason: None }
}

fn temp_path(_name: &str) -> (tempfile::TempDir, std::path::PathBuf) {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("s.messages.jsonl");
    (dir, path)
}

#[test]
fn commit_keeps_full_history_and_sends_summary_plus_tail() {
    let (_dir, path) = temp_path("commit");
    let rec = HistoryRecorder::open(path.clone(), Vec::new());
    rec.record(user("first 中文"));
    rec.record(user("second"));
    rec.commit_compaction("SUM".into(), boundary_line(100, 10, 5, Some(usage(7)), "manual", 0), 0).unwrap();
    rec.record(user("after"));
    assert_eq!(rec.full_snapshot().len(), 3);
    let sent = rec.snapshot();
    assert!(matches!(&sent[0], HistoryEntry::Injected { text } if text == "SUM"));
    assert_eq!(sent.len(), 2);
    assert_eq!(rec.compacted_at(), 1);
    assert_eq!(rec.compaction_state().usages, vec![usage(7)]);
}

#[test]
fn file_keeps_original_lines_and_appends_two() {
    let (_dir, path) = temp_path("file");
    let rec = HistoryRecorder::open(path.clone(), Vec::new());
    rec.record(user("u1"));
    rec.commit_compaction("S".into(), boundary_line(1, 2, 3, None, "manual", 0), 0).unwrap();
    let text = std::fs::read_to_string(&path).unwrap();
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(lines.len(), 3);
    assert!(lines[1].contains("compact_boundary"));
    assert!(lines[2].contains("\"isCompactSummary\":true"));
}

#[test]
fn restore_reads_last_complete_group_and_sums_usage() {
    let (_dir, path) = temp_path("restore");
    let rec = HistoryRecorder::open(path.clone(), Vec::new());
    rec.record(user("a"));
    rec.commit_compaction("S1".into(), boundary_line(1, 1, 1, Some(usage(10)), "manual", 0), 0).unwrap();
    rec.record(user("b"));
    rec.commit_compaction("S2".into(), boundary_line(1, 1, 1, Some(usage(20)), "manual", 0), 0).unwrap();
    rec.record(user("c"));
    let active = read_active_history(&path).unwrap();
    assert_eq!(active.entries.len(), 3);
    assert_eq!(active.compaction.summary.as_deref(), Some("S2"));
    assert_eq!(active.compaction.start, 2);
    assert_eq!(active.compaction.usages.len(), 2);
    let restored = HistoryRecorder::open(path, active.entries.clone());
    restored.restore_compaction(active.compaction.clone());
    assert_eq!(restored.snapshot(), rec.snapshot());
    assert_eq!(restored.compaction_state().usages, rec.compaction_state().usages);
}

#[test]
fn truncated_second_group_falls_back_to_previous() {
    let (_dir, path) = temp_path("trunc");
    let rec = HistoryRecorder::open(path.clone(), Vec::new());
    rec.record(user("a"));
    rec.commit_compaction("S1".into(), boundary_line(1, 1, 1, Some(usage(10)), "manual", 0), 0).unwrap();
    rec.record(user("b"));
    // 模擬寫到一半：只有 boundary 行，summary 行被截斷。
    let mut f = std::fs::OpenOptions::new().append(true).open(&path).unwrap();
    use std::io::Write;
    writeln!(f, "{}", boundary_line(1, 1, 1, Some(usage(99)), "manual", 0)).unwrap();
    write!(f, "{{\"type\":\"compact_summary\",\"isCompactSummary\":tr").unwrap();
    let active = read_active_history(&path).unwrap();
    assert_eq!(active.compaction.summary.as_deref(), Some("S1"));
    assert_eq!(active.compaction.usages.len(), 1);
    assert_eq!(active.entries.len(), 2);
}

#[test]
fn no_complete_group_equals_plain_history() {
    let (_dir, path) = temp_path("plain");
    std::fs::write(&path, "{\"type\":\"user\",\"text\":\"x\"}\n").unwrap();
    let active = read_active_history(&path).unwrap();
    assert_eq!(active.compaction, CompactionState::default());
    assert_eq!(active.entries.len(), 1);
}

#[test]
fn write_failure_leaves_memory_unchanged() {
    let (_dir, path) = temp_path("fail");
    let rec = HistoryRecorder::open(path.clone(), Vec::new());
    rec.record(user("keep"));
    // 讓目標檔變成目錄，寫入必定失敗。
    std::fs::remove_file(&path).unwrap();
    std::fs::create_dir(&path).unwrap();
    assert!(rec.commit_compaction("S".into(), boundary_line(1, 1, 1, None, "manual", 0), 0).is_err());
    assert_eq!(rec.snapshot().len(), 1);
    assert_eq!(rec.compaction_state(), CompactionState::default());
}

#[test]
fn truncated_group_then_new_message_is_readable() {
    let (_dir, path) = temp_path("halfline");
    let rec = HistoryRecorder::open(path.clone(), Vec::new());
    rec.record(user("a"));
    rec.commit_compaction("S1".into(), boundary_line(1, 1, 1, None, "manual", 0), 0).unwrap();
    use std::io::Write;
    let mut f = std::fs::OpenOptions::new().append(true).open(&path).unwrap();
    write!(f, "{{\"type\":\"compact_summary\",\"isCompactSummary\":tr").unwrap();
    drop(f);
    let rec = HistoryRecorder::open(path.clone(), read_active_history(&path).unwrap().entries);
    rec.record(user("after"));
    let active = read_active_history(&path).unwrap();
    assert!(active.entries.iter().any(|e| matches!(e, HistoryEntry::User { text } if text == "after")));
}

#[test]
fn restore_fills_missing_result_before_recording_start() {
    let (_dir, path) = temp_path("fill");
    let call = serde_json::json!({"type":"assistant","text":"","tool_calls":[{"id":"t1","name":"Bash","arguments":{}}]});
    let summary_group = format!("{}\n{}\n", boundary_line(1, 1, 1, None, "manual", 0), serde_json::json!({"type":"compact_summary","isCompactSummary":true,"text":"S"}));
    let after = serde_json::json!({"type":"user","text":"after"});
    std::fs::write(&path, format!("{call}\n{summary_group}{after}\n")).unwrap();
    let active = read_active_history(&path).unwrap();
    let rec = HistoryRecorder::open(path, active.entries.clone());
    rec.restore_compaction(active.compaction.clone());
    let sent = rec.snapshot();
    assert_eq!(sent.len(), 2, "summary plus the one message after compaction: {sent:?}");
    assert!(matches!(&sent[1], HistoryEntry::User { text } if text == "after"));
}

#[test]
fn fork_copy_keeps_conversation_and_compact_lines_only() {
    let (dir, src) = temp_path("fork-src");
    let dst = dir.path().join("dst.messages.jsonl");
    let goal = "{\"type\":\"goal\",\"event\":\"start\",\"condition\":\"x\"}";
    let original = format!(
        "{}\n{goal}\n{}\n{}\n",
        serde_json::json!({"type":"user","text":"old"}),
        boundary_line(1, 1, 1, None, "manual", 0),
        serde_json::json!({"type":"compact_summary","isCompactSummary":true,"text":"S"}),
    );
    std::fs::write(&src, &original).unwrap();
    copy_conversation_lines(&src, &dst).unwrap();
    let copied = std::fs::read_to_string(&dst).unwrap();
    assert!(!copied.contains("goal"));
    assert!(copied.contains("compact_boundary") && copied.contains("isCompactSummary"));
    assert_eq!(std::fs::read_to_string(&src).unwrap(), original);
    let active = read_active_history(&dst).unwrap();
    assert_eq!(active.compaction.summary.as_deref(), Some("S"));
}

#[test]
fn pinned_summary_survives_budget_truncation() {
    use crate::history::{entry_tokens, truncate_to_budget_pinned};
    let big = |c: char| c.to_string().repeat(400);
    let entries = vec![
        HistoryEntry::Injected { text: "SUM".into() },
        user(&big('a')),
        assistant(&big('b')),
        user(&big('c')),
        assistant(&big('d')),
    ];
    let budget = entry_tokens(&entries[0]) + entry_tokens(&entries[3]) + entry_tokens(&entries[4]);
    let out = truncate_to_budget_pinned(&entries, 1, budget);
    assert!(out.truncated);
    assert!(matches!(&out.kept[0], HistoryEntry::Injected { text } if text == "SUM"));
    assert_eq!(out.kept.len(), 3);
    assert_eq!(out.dropped_messages, 2);
}

fn assistant(t: &str) -> HistoryEntry {
    HistoryEntry::Assistant { text: t.to_string(), usage: None, tool_calls: Vec::new(), thinking: Vec::new() }
}

#[test]
fn half_multibyte_char_in_trailing_line_keeps_earlier_history() {
    let (_dir, path) = temp_path("utf8");
    let rec = HistoryRecorder::open(path.clone(), Vec::new());
    rec.record(user("第一則中文"));
    rec.commit_compaction("S1".into(), boundary_line(1, 1, 1, None, "manual", 0), 0).unwrap();
    rec.record(user("第二則中文"));
    // 寫到一半：第二組的 summary 行停在「中」字的第 1 個位元組。
    let mut bytes = boundary_line(1, 1, 1, None, "manual", 0).to_string().into_bytes();
    bytes.push(b'\n');
    bytes.extend_from_slice(b"{\"type\":\"compact_summary\",\"isCompactSummary\":true,\"text\":\"");
    bytes.extend_from_slice(&"中".as_bytes()[..1]);
    let mut f = std::fs::OpenOptions::new().append(true).open(&path).unwrap();
    std::io::Write::write_all(&mut f, &bytes).unwrap();
    drop(f);
    let active = read_active_history(&path).unwrap();
    assert_eq!(active.compaction.summary.as_deref(), Some("S1"));
    assert!(active.entries.iter().any(|e| matches!(e, HistoryEntry::User { text } if text == "第二則中文")));
    assert_eq!(crate::history::read_history(&path).unwrap().len(), 2);
}

#[test]
fn zero_pinned_matches_plain_truncation() {
    use crate::history::{entry_tokens, truncate_to_budget, truncate_to_budget_pinned};
    let entries = vec![user("aaaa"), assistant("bbbb"), user("cccc"), assistant("dddd")];
    let budget = entry_tokens(&entries[2]) + entry_tokens(&entries[3]);
    assert_eq!(truncate_to_budget_pinned(&entries, 0, budget), truncate_to_budget(&entries, budget));
}

#[test]
fn commit_compaction_keep_zero_does_not_preserve() {
    let (_dir, path) = temp_path("keep0");
    let rec = HistoryRecorder::open(path.clone(), Vec::new());
    rec.record(user("a"));
    rec.record(user("b"));
    rec.record(user("c"));
    rec.commit_compaction("S".into(), boundary_line(3, 1, 1, None, "auto", 0), 0).unwrap();
    // keep = 0 → 有效起點等於紀錄筆數（全部送入摘要後，沒有尾端保留）
    assert_eq!(rec.compaction_state().start, 3);
    assert_eq!(rec.compaction_state().summary, Some("S".to_string()));
}

#[test]
fn commit_compaction_keep_one_preserves_last_entry() {
    let (_dir, path) = temp_path("keep1");
    let rec = HistoryRecorder::open(path.clone(), Vec::new());
    rec.record(user("a"));
    rec.record(user("b"));
    rec.record(user("c"));
    rec.commit_compaction("S".into(), boundary_line(3, 1, 1, None, "auto", 1), 1).unwrap();
    // keep = 1 → 有效起點 = 3 - 1 = 2，最後一筆被保留
    assert_eq!(rec.compaction_state().start, 2);
    assert_eq!(rec.compaction_state().summary, Some("S".to_string()));
    let text = std::fs::read_to_string(&path).unwrap();
    assert!(text.contains("\"preserved\":1"), "boundary 應寫入 preserved 欄位: {text}");
}

#[test]
fn read_active_history_with_preserved_starts_after_preserved() {
    let (_dir, path) = temp_path("preserved");
    std::fs::write(&path, format!(
        "{}\n{}\n{}\n",
        serde_json::json!({"type":"user","text":"old"}),
        boundary_line(3, 1, 1, None, "auto", 1),
        serde_json::json!({"type":"compact_summary","isCompactSummary":true,"text":"S"}),
    )).unwrap();
    let active = read_active_history(&path).unwrap();
    assert_eq!(active.compaction.summary.as_deref(), Some("S"));
    // 1 筆 entries，preserved=1 → start = 1 - 1 = 0
    assert_eq!(active.entries.len(), 1);
    assert_eq!(active.compaction.start, 0);
}

#[test]
fn read_active_history_without_preserved_defaults_zero() {
    let (_dir, path) = temp_path("nopreserved");
    std::fs::write(&path, format!(
        "{}\n{}\n{}\n",
        serde_json::json!({"type":"user","text":"old"}),
        boundary_line(1, 1, 1, None, "manual", 0),
        serde_json::json!({"type":"compact_summary","isCompactSummary":true,"text":"S"}),
    )).unwrap();
    let active = read_active_history(&path).unwrap();
    assert_eq!(active.compaction.summary.as_deref(), Some("S"));
    // 沒有 preserved 欄位 → start = entries.len()
    assert_eq!(active.entries.len(), 1);
    assert_eq!(active.compaction.start, 1);
}

#[test]
fn read_active_history_preserved_with_missing_tool_result() {
    let (_dir, path) = temp_path("missing");
    let call = serde_json::json!({"type":"assistant","text":"","tool_calls":[{"id":"t1","name":"Bash","arguments":{}}]});
    let after = serde_json::json!({"type":"user","text":"after"});
    std::fs::write(&path, format!(
        "{}\n{}\n{}\n{}\n",
        call,
        after,
        boundary_line(3, 1, 1, None, "auto", 1),
        serde_json::json!({"type":"compact_summary","isCompactSummary":true,"text":"S"}),
    )).unwrap();
    let active = read_active_history(&path).unwrap();
    // 缺結果的工具呼叫、使用者訊息、boundary（preserved 1）、摘要
    // fill_missing_results 補上工具結果 → entries = [assistant, tool_result, user] = 3 筆
    assert_eq!(active.entries.len(), 3);
    // preserved=1 → start = 3 - 1 = 2
    assert_eq!(active.compaction.start, 2);
    // entries[2] 是那則使用者訊息
    assert!(matches!(&active.entries[2], HistoryEntry::User { text } if text == "after"));
    assert_eq!(active.compaction.summary.as_deref(), Some("S"));
}
