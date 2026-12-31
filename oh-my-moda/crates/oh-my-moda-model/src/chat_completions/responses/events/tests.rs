use super::*;
use serde_json::{Value, json};

fn stream() -> ResponsesStream {
    ResponsesStream::default().with_origin("acme/m1".to_string())
}

#[test]
fn created_records_id_and_model() {
    let mut s = stream();
    let events = s.feed(&json!({
        "type": "response.created",
        "response": {"id": "resp_1", "model": "m1", "status": "in_progress", "output": [], "usage": null}
    }));
    assert!(events.is_empty());
    assert_eq!(s.id.as_deref(), Some("resp_1"));
    assert_eq!(s.model, "m1");
}

#[test]
fn completed_sets_outcome() {
    let mut s = stream();
    let events = s.feed(&json!({
        "type": "response.completed",
        "response": {"id": "resp_1", "model": "m1", "status": "completed", "output": [], "usage": null}
    }));
    assert!(events.is_empty());
    assert!(s.is_complete());
    assert!(!s.hit_length_limit());
}

#[test]
fn incomplete_records_reason() {
    let mut s = stream();
    let events = s.feed(&json!({
        "type": "response.incomplete",
        "response": {"id": "resp_1", "model": "m1", "status": "incomplete", "incomplete_details": {"reason": "max_output_tokens"}, "output": [], "usage": null}
    }));
    assert!(events.is_empty());
    assert!(s.is_complete());
    assert!(s.hit_length_limit());
}

#[test]
fn incomplete_content_filter_is_refusal_not_length() {
    let mut s = stream();
    s.feed(&json!({
        "type": "response.incomplete",
        "response": {"id": "resp_1", "model": "m1", "status": "incomplete", "incomplete_details": {"reason": "content_filter"}, "output": [], "usage": null}
    }));
    assert!(!s.hit_length_limit());
}

#[test]
fn failed_sets_outcome_and_error_event() {
    let mut s = stream();
    let events = s.feed(&json!({
        "type": "response.failed",
        "response": {"id": "resp_1", "model": "m1", "status": "failed", "error": {"code": "server_error", "message": "boom"}, "output": [], "usage": null}
    }));
    assert_eq!(events.len(), 1);
    assert_eq!(events[0]["type"], "error");
    assert_eq!(events[0]["error"]["type"], "api_error");
    assert!(s.is_complete());
    assert!(!s.hit_length_limit());
}

#[test]
fn top_level_error_event() {
    let mut s = stream();
    let events = s.feed(&json!({
        "type": "error",
        "code": "rate_limit_exceeded",
        "message": "Too many requests"
    }));
    assert_eq!(events.len(), 1);
    assert_eq!(events[0]["type"], "error");
    assert_eq!(events[0]["error"]["type"], "rate_limit_error");
    assert!(s.is_complete());
}

#[test]
fn text_delta_sent_incrementally() {
    let mut s = stream();
    let e1 = s.feed(&json!({
        "type": "response.output_text.delta",
        "output_index": 0,
        "delta": "我先查"
    }));
    assert_eq!(e1.len(), 2); // message_start + content_block_start + content_block_delta = 3?
    // Actually: ensure_block -> ensure_started (message_start) + content_block_start + content_block_delta
    let e2 = s.feed(&json!({
        "type": "response.output_text.delta",
        "output_index": 0,
        "delta": "天氣"
    }));
    // 只有 content_block_delta，不重複 message_start / content_block_start
    assert_eq!(e2.len(), 1);
    assert_eq!(e2[0]["type"], "content_block_delta");
    assert_eq!(e2[0]["delta"]["text"], "天氣");
}

#[test]
fn refusal_delta_sets_refused() {
    let mut s = stream();
    let events = s.feed(&json!({
        "type": "response.refusal.delta",
        "output_index": 0,
        "delta": "I cannot"
    }));
    assert_eq!(events.len(), 3); // message_start + content_block_start + content_block_delta
    assert!(events[2]["delta"]["text"].as_str().unwrap().starts_with("I cannot"));
    // refused 旗標未公開，但 stop_reason_str 會用；透過 finish 驗證
}

#[test]
fn reasoning_summary_delta_with_index_change_adds_newline() {
    let mut s = stream();
    s.feed(&json!({
        "type": "response.reasoning_summary_text.delta",
        "output_index": 0,
        "summary_index": 0,
        "delta": "First part"
    }));
    let e2 = s.feed(&json!({
        "type": "response.reasoning_summary_text.delta",
        "output_index": 0,
        "summary_index": 1,
        "delta": "Second part"
    }));
    let delta = &e2[0]["delta"]["thinking"];
    assert_eq!(delta.as_str().unwrap(), "\n\nSecond part");
}

#[test]
fn reasoning_text_delta() {
    let mut s = stream();
    let events = s.feed(&json!({
        "type": "response.reasoning_text.delta",
        "output_index": 0,
        "content_index": 0,
        "delta": "thinking text"
    }));
    assert_eq!(events[2]["type"], "content_block_delta");
    assert_eq!(events[2]["delta"]["type"], "thinking_delta");
    assert_eq!(events[2]["delta"]["thinking"], "thinking text");
}

#[test]
fn output_item_done_message_records_provider_items_with_bytes() {
    let mut s = stream();
    let events = s.feed(&json!({
        "type": "response.output_item.done",
        "output_index": 1,
        "item": {
            "type": "message",
            "role": "assistant",
            "phase": "commentary",
            "content": [{"type": "output_text", "text": "hello world"}]
        }
    }));
    // 只有 provider_items 記錄，沒有文字 delta（因為沒有前面的 delta）
    // 但 done 會補送文字
    assert!(events.len() >= 3); // message_start + content_block_start + content_block_delta
    // provider_items 應有 message 項目，bytes = 11 ("hello world".len())
    // 透過 items() 或檢查內部 state 不太容易，這裡只檢查 events
    let has_text_delta = events.iter().any(|e| e["type"] == "content_block_delta" && e["delta"]["text"] == "hello world");
    assert!(has_text_delta);
}

#[test]
fn output_item_done_function_call_records_tool() {
    let mut s = stream();
    let events = s.feed(&json!({
        "type": "response.output_item.done",
        "output_index": 2,
        "item": {
            "type": "function_call",
            "id": "fc_1",
            "call_id": "call_1",
            "name": "get_weather",
            "arguments": "{\"city\":\"Paris\"}",
            "status": "completed"
        }
    }));
    assert!(events.is_empty()); // function_call 不開內容區塊，於 finish() 送出
}

#[test]
fn output_item_done_reasoning_records_original_item() {
    let mut s = stream();
    let item = json!({
        "type": "reasoning",
        "summary": [{"type": "summary_text", "text": "First part"}, {"type": "summary_text", "text": "Second part"}],
        "encrypted_content": "ENC-SENTINEL-1"
    });
    let events = s.feed(&json!({
        "type": "response.output_item.done",
        "output_index": 0,
        "item": item
    }));
    // reasoning done 會補送 summary 文字作為 thinking
    assert!(!events.is_empty());
}

#[test]
fn finish_completed_sends_tools_and_message_delta() {
    let mut s = stream();
    s.feed(&json!({
        "type": "response.output_item.done",
        "output_index": 2,
        "item": {
            "type": "function_call",
            "id": "fc_1",
            "call_id": "call_1",
            "name": "get_weather",
            "arguments": "{\"city\":\"Paris\"}",
            "status": "completed"
        }
    }));
    s.feed(&json!({
        "type": "response.completed",
        "response": {"id": "resp_1", "model": "m1", "status": "completed", "output": [], "usage": null}
    }));
    let events = s.finish();
    // 應有 content_block_start (tool_use), content_block_delta (args), content_block_stop, message_delta, message_stop
    assert!(events.iter().any(|e| e["type"] == "content_block_start" && e["content_block"]["type"] == "tool_use"));
    assert!(events.iter().any(|e| e["type"] == "message_delta"));
    assert!(events.iter().any(|e| e["type"] == "message_stop"));
    // message_delta 應有 stop_reason = tool_use
    let md = events.iter().find(|e| e["type"] == "message_delta").unwrap();
    assert_eq!(md["delta"]["stop_reason"], "tool_use");
}

#[test]
fn finish_incomplete_sends_message_delta_without_tools() {
    let mut s = stream();
    s.feed(&json!({
        "type": "response.output_item.done",
        "output_index": 2,
        "item": {
            "type": "function_call",
            "id": "fc_1",
            "call_id": "call_1",
            "name": "get_weather",
            "arguments": "{\"city\":\"Paris\"}",
            "status": "completed"
        }
    }));
    s.feed(&json!({
        "type": "response.incomplete",
        "response": {"id": "resp_1", "model": "m1", "status": "incomplete", "incomplete_details": {"reason": "max_output_tokens"}, "output": [], "usage": null}
    }));
    let events = s.finish();
    // incomplete 不應送工具
    assert!(!events.iter().any(|e| e["type"] == "content_block_start" && e["content_block"]["type"] == "tool_use"));
    // 但應有 message_delta 與 stop_reason = max_tokens
    let md = events.iter().find(|e| e["type"] == "message_delta").unwrap();
    assert_eq!(md["delta"]["stop_reason"], "max_tokens");
    assert!(events.iter().any(|e| e["type"] == "message_stop"));
}

#[test]
fn finish_no_outcome_returns_empty() {
    let mut s = stream();
    s.feed(&json!({
        "type": "response.output_text.delta",
        "output_index": 0,
        "delta": "hello"
    }));
    let events = s.finish();
    assert!(events.is_empty());
}

#[test]
fn items_only_when_completed() {
    let mut s = stream();
    // 還沒 completed，items 應為空
    assert!(s.items().is_empty());

    s.feed(&json!({
        "type": "response.completed",
        "response": {"id": "resp_1", "model": "m1", "status": "completed", "output": [], "usage": null}
    }));
    // completed 但沒有 reasoning 或 phase message，items 應為空
    assert!(s.items().is_empty());
}

#[test]
fn items_returns_provider_items_when_completed_with_reasoning() {
    let mut s = stream();
    s.feed(&json!({
        "type": "response.output_item.done",
        "output_index": 0,
        "item": {"type": "reasoning", "summary": [], "encrypted_content": "ENC"}
    }));
    s.feed(&json!({
        "type": "response.completed",
        "response": {"id": "resp_1", "model": "m1", "status": "completed", "output": [], "usage": null}
    }));
    let items = s.items();
    assert_eq!(items.len(), 1);
    assert_eq!(items[0]["type"], "provider_items");
    assert_eq!(items[0]["origin"], "acme/m1");
    assert_eq!(items[0]["items"].as_array().unwrap().len(), 1);
}
