use super::*;
use crate::history::{copy_conversation_lines, read_active_history, read_history, HistoryEntry};

fn usage(input_tokens: u64, output_tokens: u64) -> Usage {
    Usage { input_tokens, output_tokens, ..Default::default() }
}

/// 逐次加總、依模型分開；長提示逐次判斷。不影響對話內容，分支時一起複製。
#[test]
fn usage_lines_are_summed_per_model_and_stay_out_of_the_conversation() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("s.messages.jsonl");
    let recorder = HistoryRecorder::open(path.clone(), Vec::new());
    recorder.record(HistoryEntry::User { text: "hi".into() });
    recorder.record_request_usage("a", &usage(60_000, 1));
    recorder.record_request_usage("b", &usage(5, 6));
    recorder.record_request_usage("a", &usage(60_000, 2));
    std::fs::OpenOptions::new().append(true).open(&path).and_then(|mut f| {
        std::io::Write::write_all(&mut f, b"{\"type\":\"request_usage\",\"model\":\"a\"}\n{\"type\":\"request_usage\",\"us")
    }).unwrap();

    let active = read_active_history(&path).unwrap();
    let rows: Vec<_> = active.requests.iter().map(|(m, u)| (m.as_str(), u.input_tokens, u.output_tokens)).collect();
    assert_eq!(rows, [("a", 120_000, 3), ("b", 5, 6)]);
    assert_eq!(active.requests["a"].long_prompt, None, "兩次都不是長提示");
    assert_eq!(active.entries, [HistoryEntry::User { text: "hi".into() }]);
    assert_eq!(read_history(&path).unwrap(), active.entries);

    let fork = dir.path().join("fork.messages.jsonl");
    copy_conversation_lines(&path, &fork).unwrap();
    assert_eq!(read_active_history(&fork).unwrap(), active);
}

#[test]
fn an_unsaved_conversation_writes_nothing() {
    let recorder = HistoryRecorder::in_memory();
    recorder.record_request_usage("a", &usage(1, 1));
    assert_eq!(recorder.transcript_path(), None);
}
