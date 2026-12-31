use super::*;
use crate::history::{copy_conversation_lines, read_active_history, read_history, HistoryEntry};

#[test]
fn line_changes_are_recorded_and_accumulated_but_not_in_conversation() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("s.messages.jsonl");
    let recorder = HistoryRecorder::open(path.clone(), Vec::new());
    recorder.record_line_changes(3, 1);
    recorder.record_line_changes(2, 0);
    assert_eq!(recorder.line_changes(), (5, 1));

    let active = read_active_history(&path).unwrap();
    assert_eq!(active.lines, (5, 1));
    assert_eq!(active.entries, Vec::<HistoryEntry>::new());
    assert_eq!(read_history(&path).unwrap(), Vec::<HistoryEntry>::new());

    // Fork 也會把 line_changes 行一併複製，累計值保留。
    let fork = dir.path().join("fork.messages.jsonl");
    copy_conversation_lines(&path, &fork).unwrap();
    assert_eq!(read_active_history(&fork).unwrap().lines, (5, 1));
}

#[test]
fn parse_ignores_other_lines() {
    let v = serde_json::from_str::<serde_json::Value>(r#"{"type":"request_usage","model":"x"}"#).unwrap();
    assert_eq!(super::parse(&v), None);
    let v = serde_json::from_str::<serde_json::Value>(r#"{"type":"line_changes","added":4,"removed":2}"#).unwrap();
    assert_eq!(super::parse(&v), Some((4, 2)));
}

#[test]
fn an_unsaved_conversation_writes_nothing() {
    let recorder = HistoryRecorder::in_memory();
    recorder.record_line_changes(1, 1);
    assert_eq!(recorder.transcript_path(), None);
    assert_eq!(recorder.line_changes(), (1, 1));
}

#[test]
fn restore_line_changes_then_accumulate_and_file_has_one_more_line() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("s.messages.jsonl");
    let recorder = HistoryRecorder::open(path.clone(), Vec::new());
    recorder.restore_line_changes((5, 1));
    assert_eq!(recorder.line_changes(), (5, 1));
    recorder.record_line_changes(2, 0);
    assert_eq!(recorder.line_changes(), (7, 1));
    // restore 不寫檔，檔案只多 record_line_changes 寫的一行。
    let n = std::fs::read_to_string(&path).unwrap().lines().count();
    assert_eq!(n, 1);
}

#[test]
fn commit_compaction_does_not_change_line_changes() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("s.messages.jsonl");
    let recorder = HistoryRecorder::open(path.clone(), Vec::new());
    recorder.record_line_changes(3, 1);
    assert_eq!(recorder.line_changes(), (3, 1));
    let boundary = serde_json::json!({"type":"system","subtype":"compact_boundary","trigger":"auto","pre_tokens":10,"post_tokens":5,"duration_ms":1});
    recorder.commit_compaction("summary".into(), boundary, 0).unwrap();
    assert_eq!(recorder.line_changes(), (3, 1));
    // 重讀檔案的 lines 也不變（只多 compact 兩行）。
    let active = read_active_history(&path).unwrap();
    assert_eq!(active.lines, (3, 1));
}
