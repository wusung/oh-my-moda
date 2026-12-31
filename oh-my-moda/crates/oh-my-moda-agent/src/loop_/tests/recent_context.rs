use super::*;
use crate::history::{HistoryEntry, HistoryRecorder};
use std::sync::Arc;
use tempfile::tempdir;

/// D-119：recent_user_context() 只保留最近 5 則使用者訊息，
/// 不包含助手文字與工具結果；超過 5 則時捨棄較舊的、保留最新的。
#[test]
fn recent_user_context_keeps_latest_five_user_messages() {
    let dir = tempdir().expect("tempdir");
    let recorder = HistoryRecorder::open(dir.path().join("messages.jsonl"), Vec::new());

    // 紀錄 7 則使用者訊息，夾雜助手文字與工具結果
    recorder.record(HistoryEntry::User { text: "User: message 1".to_string() });
    recorder.record(HistoryEntry::Assistant { text: "Assistant: thinking".to_string(), usage: None, tool_calls: Vec::new(), thinking: Vec::new() });
    recorder.record(HistoryEntry::User { text: "User: message 2".to_string() });
    recorder.record(HistoryEntry::ToolResult { tool_call_id: "call_1".to_string(), content: "tool result".to_string(), is_error: false });
    recorder.record(HistoryEntry::User { text: "User: message 3".to_string() });
    recorder.record(HistoryEntry::User { text: "User: message 4".to_string() });
    recorder.record(HistoryEntry::Assistant { text: "Assistant: more thinking".to_string(), usage: None, tool_calls: Vec::new(), thinking: Vec::new() });
    recorder.record(HistoryEntry::User { text: "User: message 5".to_string() });
    recorder.record(HistoryEntry::User { text: "User: message 6".to_string() });
    recorder.record(HistoryEntry::User { text: "User: message 7".to_string() });

    let tools = HashMap::new();
    let settings = Arc::new(Settings::default());
    let mock_model = MockModel { responses: vec![], call_count: AtomicUsize::new(0) };
    let mut loop_ = AgenticLoop::new(Arc::new(mock_model), tools, settings);
    loop_.history_recorder = Some(recorder);

    let ctx = loop_.recent_user_context();
    assert_eq!(ctx.len(), 5, "只應回傳最近 5 則使用者訊息: {ctx:?}");
    assert_eq!(ctx[0], "User: message 3", "第 3 則應為第一個: {ctx:?}");
    assert_eq!(ctx[1], "User: message 4", "{ctx:?}");
    assert_eq!(ctx[2], "User: message 5", "{ctx:?}");
    assert_eq!(ctx[3], "User: message 6", "{ctx:?}");
    assert_eq!(ctx[4], "User: message 7", "最新訊息應在第 5 位: {ctx:?}");
    // 不應包含助手文字或工具結果
    assert!(!ctx.iter().any(|s| s.contains("Assistant")), "不應包含助手文字: {ctx:?}");
    assert!(!ctx.iter().any(|s| s.contains("tool result")), "不應包含工具結果: {ctx:?}");
}

/// SA-347：子代理沒有使用者對話，recent_user_context() 一律回空，避免把
/// 模型產生的委派內容當成使用者說的話影響 auto 模式分類器。
#[test]
fn recent_user_context_subagent_returns_empty() {
    let dir = tempdir().expect("tempdir");
    let recorder = HistoryRecorder::open(dir.path().join("messages.jsonl"), Vec::new());
    recorder.record(HistoryEntry::User { text: "User: message 1".to_string() });

    let tools = HashMap::new();
    let settings = Arc::new(Settings::default());
    let mock_model = MockModel { responses: vec![], call_count: AtomicUsize::new(0) };
    let mut loop_ = AgenticLoop::new(Arc::new(mock_model), tools, settings);
    loop_.history_recorder = Some(recorder);
    loop_.is_subagent = true;

    let ctx = loop_.recent_user_context();
    assert!(ctx.is_empty(), "子代理應回空清單: {ctx:?}");
}
