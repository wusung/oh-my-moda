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
