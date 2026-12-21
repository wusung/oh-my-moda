//! D-089：transcript 保留 thinking（含 signature），舊 transcript 相容。

use oh_my_moda_agent::history::{HistoryEntry, HistoryRecorder, read_history};
use oh_my_moda_model::ThinkingBlock;
use oh_my_moda_model::traits::Generation;

#[test]
fn recorded_thinking_round_trips_to_generation() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("s.messages.jsonl");
    let thinking = vec![
        ThinkingBlock::Thinking { thinking: "t".into(), signature: "sig".into() },
        ThinkingBlock::Redacted { data: "enc".into() },
    ];
    let generation = Generation { thinking: thinking.clone(), text: "a".into(), ..Default::default() };
    HistoryRecorder::open(path.clone(), Vec::new()).record_assistant(&generation);
    let entries = read_history(&path).unwrap();
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0].to_generation().thinking, thinking);
}

#[test]
fn old_transcript_without_thinking_still_loads() {
    let entry: HistoryEntry = serde_json::from_str(r#"{"type":"assistant","text":"a"}"#).unwrap();
    assert!(entry.to_generation().thinking.is_empty());
    assert!(!serde_json::to_string(&entry).unwrap().contains("thinking"));
}
