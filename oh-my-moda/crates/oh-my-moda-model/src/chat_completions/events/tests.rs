use super::*;
use crate::anthropic::sse::SseAccumulator;
use crate::traits::Generation;
use crate::anthropic::sse_error::StreamApiError;
use crate::error::{http_status_of, TransportError, TransportKind};
use serde_json::{json, Value};

/// 把片段依序送進 `ChatStream`，將產生的事件以 `SseAccumulator::feed_line`
/// 累積，再呼叫 `finish`；回傳（收到的事件陣列、`finish` 產生的 Generation）。
fn run(fragments: &[Value]) -> (Vec<Value>, Result<Generation, anyhow::Error>) {
    let mut chat = ChatStream::default();
    let mut collected: Vec<Value> = Vec::new();
    let mut acc = SseAccumulator::default();
    for f in fragments {
        for ev in chat.feed(f) {
            collected.push(ev.clone());
            let line = format!("data: {}\n\n", ev);
            acc.feed_line(&line, &mut |_| {}).unwrap();
        }
    }
    for ev in chat.finish() {
        collected.push(ev.clone());
        let line = format!("data: {}\n\n", ev);
        acc.feed_line(&line, &mut |_| {}).unwrap();
    }
    (collected, acc.finish(0))
}

fn events_array(json_value: Value) -> Vec<Value> {
    serde_json::from_value::<Vec<Value>>(json_value).unwrap()
}

#[tokio::test]
async fn t18_thinking_text_two_tools_full_array() {
    let fragments = vec![
        json!({
            "id": "cmpl-1",
            "model": "m1",
            "choices": [{"index": 0, "delta": {"reasoning_content": "thinking"}}]
        }),
        json!({
            "choices": [{"index": 0, "delta": {"content": "hello"}}]
        }),
        json!({
            "choices": [{"index": 0, "delta": {
                "tool_calls": [{"index": 0, "id": "call_1", "function": {"name": "Read", "arguments": "{\"p\":1}"}}]
            }}]
        }),
        json!({
            "choices": [{"index": 0, "delta": {
                "tool_calls": [{"index": 1, "id": "call_2", "function": {"name": "Write", "arguments": "{}"}}],
                "finish_reason": "tool_calls"
            }}],
            "usage": {"prompt_tokens": 100, "cached_tokens": 40, "output_tokens": 10}
        }),
    ];
    let (events, generation) = run(&fragments);
    let expected = events_array(json!([
        {"type": "message_start", "message": {"id": "cmpl-1", "type": "message", "role": "assistant", "model": "m1", "content": []}},
        {"type": "content_block_start", "index": 0, "content_block": {"type": "thinking", "thinking": "", "signature": ""}},
        {"type": "content_block_delta", "index": 0, "delta": {"type": "thinking_delta", "thinking": "thinking"}},
        {"type": "content_block_stop", "index": 0},
        {"type": "content_block_start", "index": 1, "content_block": {"type": "text"}},
        {"type": "content_block_delta", "index": 1, "delta": {"type": "text_delta", "text": "hello"}},
        {"type": "content_block_stop", "index": 1},
        {"type": "content_block_start", "index": 2, "content_block": {"type": "tool_use", "id": "call_1", "name": "Read", "input": {}}},
        {"type": "content_block_delta", "index": 2, "delta": {"type": "input_json_delta", "partial_json": "{\"p\":1}"}},
        {"type": "content_block_stop", "index": 2},
        {"type": "content_block_start", "index": 3, "content_block": {"type": "tool_use", "id": "call_2", "name": "Write", "input": {}}},
        {"type": "content_block_stop", "index": 3},
        {"type": "message_delta", "delta": {"stop_reason": "tool_use"}, "usage": {"input_tokens": 60, "output_tokens": 10}},
        {"type": "message_stop"}
    ]));
    assert_eq!(events, expected, "events: {events:#?}");
    let generation = generation.expect("有 finish_reason 應成功");
    assert_eq!(generation.text, "hello");
    assert_eq!(generation.tool_calls.len(), 2);
    assert_eq!(generation.tool_calls[0].id, "call_1");
    assert_eq!(generation.tool_calls[0].name, "Read");
    assert_eq!(generation.tool_calls[0].args, json!({"p": 1}));
    assert_eq!(generation.tool_calls[1].id, "call_2");
    assert_eq!(generation.tool_calls[1].name, "Write");
    assert_eq!(generation.tool_calls[1].args, json!({}));
    let u = generation.usage.expect("有 usage");
    assert_eq!(u.input_tokens, 60);
    assert_eq!(u.cache_read_input_tokens, 40);
    assert_eq!(u.output_tokens, 10);
    assert!(u.has_tokens());
}

#[tokio::test]
async fn t1_two_tools_interleaved_params() {
    let fragments = vec![
        json!({
            "id": "cmpl-2",
            "model": "m1",
            "choices": [{"index": 0, "delta": {
                "tool_calls": [{"index": 0, "id": "call_a", "function": {"name": "A", "arguments": "{\"a\":"}}]
            }}]
        }),
        json!({
            "choices": [{"index": 0, "delta": {
                "tool_calls": [{"index": 1, "id": "call_b", "function": {"name": "B", "arguments": "{\"b\":"}}]
            }}]
        }),
        json!({
            "choices": [{"index": 0, "delta": {
                "tool_calls": [{"index": 0, "id": "call_a", "function": {"name": "A", "arguments": "\"c\"}"}}]
            }}]
        }),
        json!({
            "choices": [{"index": 0, "delta": {
                "tool_calls": [{"index": 1, "id": "call_b", "function": {"name": "B", "arguments": "\"d\"}"}}],
                "finish_reason": "stop"
            }}]
        }),
    ];
    let (events, generation) = run(&fragments);
    // 無 text/thinking，只有工具；stop 但有工具呼叫 → tool_use
    let stop_reason = events.iter().find(|e| e["type"] == "message_delta")
        .and_then(|e| e["delta"]["stop_reason"].as_str())
        .unwrap();
    assert_eq!(stop_reason, "tool_use");
    let generation = generation.expect("應成功");
    assert_eq!(generation.tool_calls.len(), 2);
    assert_eq!(generation.tool_calls[0].args, json!({"a": "c"}));
    assert_eq!(generation.tool_calls[1].args, json!({"b": "d"}));
}

#[tokio::test]
async fn t3_usage_after_finish_reason_and_null_usage() {
    // 用量在 finish_reason 之後的片段
    let fragments = vec![
        json!({
            "id": "cmpl-3",
            "model": "m1",
            "choices": [{"index": 0, "delta": {"content": "hi", "finish_reason": "length"}}]
        }),
        json!({
            "choices": [{"index": 0, "delta": {}}],
            "usage": {"prompt_tokens": 100, "cached_tokens": 40}
        }),
    ];
    let (_, generation) = run(&fragments);
    let generation = generation.expect("應成功");
    let u = generation.usage.expect("usage 應出現在最後");
    assert_eq!(u.input_tokens, 60);
    assert_eq!(u.cache_read_input_tokens, 40);
    assert_eq!(u.output_tokens, 0);

    // 每個片段都帶 "usage": null → 不影響，且沒有其他 usage 時無 usage
    let fragments = vec![
        json!({
            "id": "cmpl-3b",
            "model": "m1",
            "choices": [{"index": 0, "delta": {"content": "hi", "finish_reason": "stop"}}]
        }),
        json!({
            "choices": [{"index": 0, "delta": {}}],
            "usage": serde_json::Value::Null
        }),
    ];
    let (_, generation) = run(&fragments);
    let generation = generation.expect("應成功");
    assert!(generation.usage.is_none() || !generation.usage.as_ref().unwrap().has_tokens());
}

#[tokio::test]
async fn t5_no_finish_reason_is_error() {
    let fragments = vec![json!({
        "id": "cmpl-5",
        "model": "m1",
        "choices": [{"index": 0, "delta": {"content": "hi"}}]
    })];
    let (_, generation) = run(&fragments);
    let err = generation.expect_err("沒 finish_reason 應錯誤");
    let te = err.downcast_ref::<TransportError>().expect("應為 TransportError");
    assert!(matches!(te.kind, TransportKind::Connection));

    // 對照：有 finish_reason 但沒 [DONE] → 成功
    let fragments = vec![json!({
        "id": "cmpl-5b",
        "model": "m1",
        "choices": [{"index": 0, "delta": {"content": "hi", "finish_reason": "stop"}}]
    })];
    let (_, generation) = run(&fragments);
    generation.expect("有 finish_reason 應成功");
}

#[tokio::test]
async fn t6_stream_error_maps_type() {
    let fragments = vec![json!({
        "error": {"message": "boom", "type": "server_error"}
    })];
    let (events, _) = run(&fragments);
    assert_eq!(events.len(), 1);
    assert_eq!(events[0]["type"], "error");
    assert_eq!(events[0]["error"]["type"], "api_error");
    assert_eq!(events[0]["error"]["message"], "boom");
    let err: anyhow::Error = anyhow::anyhow!(
        StreamApiError::from_event(&events[0], false).expect("type is error")
    );
    assert_eq!(http_status_of(&err), Some(500));

    let fragments = vec![json!({
        "error": {"message": "bad request", "type": "invalid_request_error", "code": "400"}
    })];
    let (events, _) = run(&fragments);
    assert_eq!(events[0]["error"]["type"], "invalid_request_error");
    let err: anyhow::Error = anyhow::anyhow!(
        StreamApiError::from_event(&events[0], false).expect("type is error")
    );
    assert_eq!(http_status_of(&err), None);
}

#[test]
fn is_complete_before_and_after_finish_reason() {
    let mut chat = ChatStream::default();
    assert!(!chat.is_complete());
    chat.feed(&json!({
        "id": "cmpl",
        "model": "m1",
        "choices": [{"index": 0, "delta": {"content": "hi", "finish_reason": "stop"}}]
    }));
    assert!(chat.is_complete());
}
