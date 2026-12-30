use super::*;
use crate::loop_::tests::tool_call_model;
use crate::tool::mcp::SECTION_SLOT;
use oh_my_moda_config::Settings;
use std::collections::HashMap;
use std::sync::Arc;

fn with_reminder(reminder: Option<&str>) -> AgenticLoop {
    let mut loop_ = AgenticLoop::new(Arc::new(tool_call_model("unused", Value::Null)), HashMap::new(), Arc::new(Settings::default()));
    loop_.context_reminder = reminder.map(str::to_string);
    loop_
}

fn sent(loop_: &AgenticLoop) -> Vec<Value> {
    let query = Generation { text: "user query".to_string(), ..Default::default() };
    serde_json::from_str(&loop_.format_messages_for_openai(&[query])).unwrap()
}

/// 有內容時，提醒是第一則使用者訊息，原本的訊息在後面。
#[test]
fn the_reminder_is_the_first_user_message() {
    let loop_ = with_reminder(Some("REMINDER"));
    let wrapped = system_reminder::wrap("REMINDER");
    assert_eq!(loop_.context_reminder_text().as_deref(), Some(wrapped.as_str()));
    let messages = sent(&loop_);
    assert_eq!(messages.len(), 2);
    assert_eq!((&messages[0]["role"], &messages[0]["content"]), (&"user".into(), &wrapped.into()));
    assert_eq!((&messages[1]["role"], &messages[1]["content"]), (&"user".into(), &"user query".into()));
}

/// 沒有提醒，或只有沒填內容的 MCP 說明位置：不多出訊息。
#[test]
fn an_empty_reminder_adds_no_message() {
    for reminder in [None, Some(SECTION_SLOT)] {
        let loop_ = with_reminder(reminder);
        assert_eq!(loop_.context_reminder_text(), None, "{reminder:?}");
        let messages = sent(&loop_);
        assert_eq!(messages.len(), 1, "{reminder:?}");
        assert_eq!(messages[0]["content"], "user query");
    }
}
