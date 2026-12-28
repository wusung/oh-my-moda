use super::*;
use crate::history::{HistoryEntry, HistoryRecorder};
use oh_my_moda_model::traits::Usage;

fn user(t: &str) -> HistoryEntry {
    HistoryEntry::User { text: t.to_string() }
}

fn usage(n: u64) -> Usage {
    Usage { input_tokens: n, cache_creation_input_tokens: 0, cache_read_input_tokens: 0, output_tokens: 1, api_duration_ms: 0, stop_reason: None }
}

fn temp_path(name: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("sa347-compaction-{}-{}", std::process::id(), name));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir.join("s.messages.jsonl")
}

#[test]
fn commit_keeps_full_history_and_sends_summary_plus_tail() {
    let path = temp_path("commit");
    let rec = HistoryRecorder::open(path.clone(), Vec::new());
    rec.record(user("first 中文"));
    rec.record(user("second"));
    rec.commit_compaction("SUM".into(), boundary_line(100, 10, 5, Some(usage(7)))).unwrap();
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
    let path = temp_path("file");
    let rec = HistoryRecorder::open(path.clone(), Vec::new());
    rec.record(user("u1"));
    rec.commit_compaction("S".into(), boundary_line(1, 2, 3, None)).unwrap();
    let text = std::fs::read_to_string(&path).unwrap();
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(lines.len(), 3);
    assert!(lines[1].contains("compact_boundary"));
    assert!(lines[2].contains("\"isCompactSummary\":true"));
}

#[test]
fn restore_reads_last_complete_group_and_sums_usage() {
    let path = temp_path("restore");
    let rec = HistoryRecorder::open(path.clone(), Vec::new());
    rec.record(user("a"));
    rec.commit_compaction("S1".into(), boundary_line(1, 1, 1, Some(usage(10)))).unwrap();
    rec.record(user("b"));
    rec.commit_compaction("S2".into(), boundary_line(1, 1, 1, Some(usage(20)))).unwrap();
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
    let path = temp_path("trunc");
    let rec = HistoryRecorder::open(path.clone(), Vec::new());
    rec.record(user("a"));
    rec.commit_compaction("S1".into(), boundary_line(1, 1, 1, Some(usage(10)))).unwrap();
    rec.record(user("b"));
    // 模擬寫到一半：只有 boundary 行，summary 行被截斷。
    let mut f = std::fs::OpenOptions::new().append(true).open(&path).unwrap();
    use std::io::Write;
    writeln!(f, "{}", boundary_line(1, 1, 1, Some(usage(99)))).unwrap();
    write!(f, "{{\"type\":\"compact_summary\",\"isCompactSummary\":tr").unwrap();
    let active = read_active_history(&path).unwrap();
    assert_eq!(active.compaction.summary.as_deref(), Some("S1"));
    assert_eq!(active.compaction.usages.len(), 1);
    assert_eq!(active.entries.len(), 2);
}

#[test]
fn no_complete_group_equals_plain_history() {
    let path = temp_path("plain");
    std::fs::write(&path, "{\"type\":\"user\",\"text\":\"x\"}\n").unwrap();
    let active = read_active_history(&path).unwrap();
    assert_eq!(active.compaction, CompactionState::default());
    assert_eq!(active.entries.len(), 1);
}

#[test]
fn write_failure_leaves_memory_unchanged() {
    let path = temp_path("fail");
    let rec = HistoryRecorder::open(path.clone(), Vec::new());
    rec.record(user("keep"));
    // 讓目標檔變成目錄，寫入必定失敗。
    std::fs::remove_file(&path).unwrap();
    std::fs::create_dir(&path).unwrap();
    assert!(rec.commit_compaction("S".into(), boundary_line(1, 1, 1, None)).is_err());
    assert_eq!(rec.snapshot().len(), 1);
    assert_eq!(rec.compaction_state(), CompactionState::default());
}
