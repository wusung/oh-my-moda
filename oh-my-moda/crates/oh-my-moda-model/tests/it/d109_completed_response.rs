//! D-109：收到 `stop_reason` 之後才中斷的回應視為完整（REQ-168 AC-168-40）。

#[path = "d106_support/mod.rs"]
mod d106_support;
use d106_support::*;
use oh_my_moda_model::traits::{Generation, Model};
use oh_my_moda_model::{AnthropicModel, ClientTimeouts, RetryPolicy};
use serde_json::{Value, json};
use std::time::Duration;

/// 送出 `script`，回傳結果與請求次數。
async fn run(script: Vec<Act>) -> (anyhow::Result<Generation>, usize) {
    let stub = stub(Path::Anthropic, script).await;
    let timeouts = ClientTimeouts { connect: Duration::from_secs(5), read: Duration::from_secs(5), ..Default::default() };
    let model = AnthropicModel::with_timeouts(stub.url(), Some("test-key".into()), "m".into(), timeouts)
        .with_default_max_tokens(1000)
        .with_retry_policy(RetryPolicy::default())
        .with_retry_timer(FakeClock::fixed(0.0));
    let mut sink = |_: Value| {};
    let result = model.generate_with_events("hi", None, &mut sink).await;
    (result, stub.requests())
}

fn text_block() -> Vec<Value> {
    vec![
        json!({"type": "message_start", "message": {"usage": {"input_tokens": 7, "output_tokens": 1}}}),
        json!({"type": "content_block_start", "index": 0, "content_block": {"type": "text", "text": ""}}),
        json!({"type": "content_block_delta", "index": 0, "delta": {"type": "text_delta", "text": "full"}}),
        json!({"type": "content_block_stop", "index": 0}),
    ]
}

fn stop(reason: &str) -> Value {
    json!({"type": "message_delta", "delta": {"stop_reason": reason}, "usage": {"output_tokens": 9}})
}

fn error(kind: &str) -> Value {
    json!({"type": "error", "error": {"type": kind, "message": "boom"}})
}

fn assert_full(result: anyhow::Result<Generation>, requests: usize) {
    let generation = result.expect("回應已完整，應成功");
    assert_eq!(generation.text, "full");
    assert_eq!(generation.usage.expect("usage").output_tokens, 9);
    assert_eq!(requests, 1, "不得重送");
}

#[tokio::test]
async fn a_connection_lost_after_the_stop_reason_keeps_the_response() {
    let mut events = text_block();
    events.push(stop("end_turn"));
    let (result, requests) = run(vec![Act::SseThenDrop(events.clone())]).await;
    assert_full(result, requests);
    let (result, requests) = run(vec![Act::Sse(events)]).await;
    assert_full(result, requests);
}

#[tokio::test]
async fn a_server_error_after_the_stop_reason_keeps_the_response() {
    let mut events = text_block();
    events.extend([stop("end_turn"), error("overloaded_error")]);
    let (result, requests) = run(vec![Act::Sse(events)]).await;
    assert_full(result, requests);
}

#[tokio::test]
async fn a_finished_tool_call_is_returned_once() {
    let mut events = text_block();
    events.extend([
        json!({"type": "content_block_start", "index": 1,
               "content_block": {"type": "tool_use", "id": "toolu_1", "name": "read", "input": {}}}),
        json!({"type": "content_block_stop", "index": 1}),
        stop("tool_use"),
    ]);
    let (result, requests) = run(vec![Act::SseThenDrop(events)]).await;
    let generation = result.expect("回應已完整，應成功");
    assert_eq!(generation.tool_calls.len(), 1);
    assert_eq!(generation.tool_calls[0].name, "read");
    assert_eq!(requests, 1);
}

#[tokio::test]
async fn other_endings_still_fail() {
    let (result, requests) = run(vec![Act::SseThenDrop(text_block())]).await;
    assert!(result.is_err(), "沒有 stop_reason 仍是錯誤");
    assert_eq!(requests, 1);

    let mut events = text_block();
    events.extend([stop("end_turn"), error("invalid_request_error")]);
    let (result, _) = run(vec![Act::Sse(events)]).await;
    assert!(result.is_err(), "不是中斷的錯誤照常回報");

    let mut events = text_block();
    events.push(stop("max_tokens"));
    let (result, _) = run(vec![Act::SseThenDrop(events)]).await;
    assert!(result.unwrap_err().to_string().contains("output token maximum"));
}
