//! D-048：串流錯誤不得被吞。
//!
//! (a) 串流中的 `{"type":"error"}` 事件 → Err（含 error.type 與 message）
//! (b) overloaded_error／HTTP 529 在尚未輸出內容前重試，之後成功
//! (c) 串流沒收到 `message_stop` 就結束 → Err
//! (e) 正常串流不受影響
//!
//! 假伺服器依連線順序回應 `responses` 中的一筆（超出時重複最後一筆），並計算連線數。

use oh_my_moda_model::traits::Model;
use oh_my_moda_model::{AnthropicModel, ClientTimeouts, RetryPolicy};
use serde_json::{Value, json};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};

/// (HTTP 狀態, content-type, 本體)
type Reply = (u16, &'static str, String);

fn model(addr: std::net::SocketAddr) -> AnthropicModel {
    AnthropicModel::with_timeouts(
        format!("http://{}", addr),
        Some("test-key".to_string()),
        "test-model".to_string(),
        ClientTimeouts {
            connect: Duration::from_secs(2),
            read: Duration::from_secs(5),
            ..Default::default()
        },
    )
    .with_default_max_tokens(32_000) // D-060：固定預設，不抓模型清單（stub 依序回覆）
    .with_retry_policy(RetryPolicy {
        max_retries: 2,
        base_delay: Duration::ZERO,
        ..Default::default()
    })
}

async fn read_request(sock: &mut TcpStream) {
    let mut buf = Vec::new();
    let mut tmp = [0u8; 4096];
    loop {
        let n = sock.read(&mut tmp).await.unwrap();
        assert!(n > 0, "client closed before sending request");
        buf.extend_from_slice(&tmp[..n]);
        if let Some(end) = buf.windows(4).position(|w| w == b"\r\n\r\n") {
            let head = String::from_utf8_lossy(&buf[..end]).to_ascii_lowercase();
            let len = head
                .lines()
                .find_map(|l| l.strip_prefix("content-length:"))
                .map(|v| v.trim().parse::<usize>().unwrap())
                .unwrap_or(0);
            while buf.len() < end + 4 + len {
                let n = sock.read(&mut tmp).await.unwrap();
                assert!(n > 0);
                buf.extend_from_slice(&tmp[..n]);
            }
            return;
        }
    }
}

async fn spawn_server(responses: Vec<Reply>) -> (std::net::SocketAddr, Arc<AtomicUsize>) {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let count = Arc::new(AtomicUsize::new(0));
    let counter = count.clone();
    tokio::spawn(async move {
        loop {
            let Ok((mut sock, _)) = listener.accept().await else {
                return;
            };
            let i = counter.fetch_add(1, Ordering::SeqCst);
            let (status, ctype, body) = responses[i.min(responses.len() - 1)].clone();
            read_request(&mut sock).await;
            let head = format!(
                "HTTP/1.1 {} X\r\ncontent-type: {}\r\ncontent-length: {}\r\nconnection: close\r\n\r\n",
                status,
                ctype,
                body.len()
            );
            sock.write_all(head.as_bytes()).await.unwrap();
            sock.write_all(body.as_bytes()).await.unwrap();
            sock.flush().await.unwrap();
        }
    });
    (addr, count)
}

fn sse(events: &[Value]) -> String {
    events
        .iter()
        .map(|e| format!("event: {}\ndata: {}\n\n", e["type"].as_str().unwrap(), e))
        .collect()
}

fn ok_sse(events: &[Value]) -> Reply {
    (200, "text/event-stream", sse(events))
}

fn message_start() -> Value {
    json!({"type": "message_start", "message": {"usage": {"input_tokens": 7, "output_tokens": 1}}})
}

fn text_delta(t: &str) -> Value {
    json!({"type": "content_block_delta", "index": 0, "delta": {"type": "text_delta", "text": t}})
}

fn overloaded() -> Value {
    json!({"type": "error", "error": {"type": "overloaded_error", "message": "Overloaded"}})
}

fn normal_stream() -> Reply {
    ok_sse(&[
        message_start(),
        json!({"type": "content_block_start", "index": 0, "content_block": {"type": "text", "text": ""}}),
        text_delta("hello "),
        text_delta("world"),
        json!({"type": "content_block_stop", "index": 0}),
        json!({"type": "content_block_start", "index": 1,
               "content_block": {"type": "tool_use", "id": "toolu_1", "name": "read", "input": {}}}),
        json!({"type": "content_block_delta", "index": 1,
               "delta": {"type": "input_json_delta", "partial_json": "{\"path\":\"/tmp/x\"}"}}),
        json!({"type": "content_block_stop", "index": 1}),
        json!({"type": "message_delta", "delta": {"stop_reason": "tool_use"}, "usage": {"output_tokens": 9}}),
        json!({"type": "message_stop"}),
    ])
}

async fn run(addr: std::net::SocketAddr) -> (anyhow::Result<oh_my_moda_model::traits::Generation>, Vec<Value>) {
    let mut seen = Vec::new();
    let mut sink = |e: Value| seen.push(e);
    let result = model(addr).generate_with_events("hi", None, &mut sink).await;
    (result, seen)
}

#[tokio::test]
async fn a_stream_error_event_returns_err_with_type_and_message() {
    let (addr, _) = spawn_server(vec![ok_sse(&[message_start(), overloaded()])]).await;
    let (result, seen) = run(addr).await;
    let err = result.expect_err("error event must not be swallowed").to_string();
    assert!(err.contains("overloaded_error"), "error: {err}");
    assert!(err.contains("Overloaded"), "error: {err}");
    assert!(seen.iter().any(|e| e["type"] == "error"), "error event still forwarded to sink");
}

#[tokio::test]
async fn a_non_retryable_error_event_is_not_retried() {
    let body = ok_sse(&[json!({"type": "error",
        "error": {"type": "invalid_request_error", "message": "prompt is too long"}})]);
    let (addr, count) = spawn_server(vec![body]).await;
    let (result, _) = run(addr).await;
    let err = result.expect_err("must fail").to_string();
    assert!(err.contains("API error (invalid_request_error): prompt is too long"), "error: {err}");
    assert_eq!(count.load(Ordering::SeqCst), 1, "non-overloaded errors are not retried");
}

#[tokio::test]
async fn b_overloaded_then_success_retries_and_succeeds() {
    let (addr, count) =
        spawn_server(vec![ok_sse(&[message_start(), overloaded()]), normal_stream()]).await;
    let (result, _) = run(addr).await;
    let generation = result.expect("retry after overloaded_error must succeed");
    assert_eq!(generation.text, "hello world");
    assert_eq!(count.load(Ordering::SeqCst), 2);
}

#[tokio::test]
async fn b_http_529_then_success_retries_and_succeeds() {
    let busy = (529, "application/json",
        json!({"type": "error", "error": {"type": "overloaded_error", "message": "Overloaded"}}).to_string());
    let (addr, count) = spawn_server(vec![busy, normal_stream()]).await;
    let (result, _) = run(addr).await;
    assert_eq!(result.expect("retry after HTTP 529").text, "hello world");
    assert_eq!(count.load(Ordering::SeqCst), 2);
}

#[tokio::test]
async fn b_overloaded_gives_up_after_two_retries() {
    let (addr, count) = spawn_server(vec![ok_sse(&[message_start(), overloaded()])]).await;
    let (result, _) = run(addr).await;
    assert!(result.unwrap_err().to_string().contains("overloaded_error"));
    assert_eq!(count.load(Ordering::SeqCst), 3, "1 attempt + 2 retries");
}

#[tokio::test]
async fn b_overloaded_after_output_started_is_not_retried() {
    let body = ok_sse(&[message_start(), text_delta("partial"), overloaded()]);
    let (addr, count) = spawn_server(vec![body, normal_stream()]).await;
    let (result, _) = run(addr).await;
    assert!(result.unwrap_err().to_string().contains("overloaded_error"));
    assert_eq!(count.load(Ordering::SeqCst), 1, "no retry once text was streamed");
}

#[tokio::test]
async fn c_truncated_stream_without_message_stop_is_err() {
    let body = ok_sse(&[message_start(), text_delta("half")]);
    let (addr, _) = spawn_server(vec![body]).await;
    let (result, _) = run(addr).await;
    let err = result.expect_err("truncated stream must not be Ok").to_string();
    assert!(err.contains("stream ended before message_stop"), "error: {err}");
}

#[tokio::test]
async fn c_empty_stream_body_is_err() {
    let (addr, _) = spawn_server(vec![(200, "text/event-stream", String::new())]).await;
    let (result, _) = run(addr).await;
    assert!(result.unwrap_err().to_string().contains("stream ended before message_stop"));
}

#[tokio::test]
async fn e_normal_stream_unchanged() {
    let (addr, count) = spawn_server(vec![normal_stream()]).await;
    let (result, seen) = run(addr).await;
    let generation = result.expect("normal stream");
    assert_eq!(generation.text, "hello world");
    assert_eq!(generation.tool_calls.len(), 1);
    assert_eq!(generation.tool_calls[0].id, "toolu_1");
    assert_eq!(generation.tool_calls[0].name, "read");
    assert_eq!(generation.tool_calls[0].args, json!({"path": "/tmp/x"}));
    let usage = generation.usage.expect("usage");
    assert_eq!((usage.input_tokens, usage.output_tokens), (7, 9));
    assert_eq!(usage.stop_reason, Some(oh_my_moda_model::StopReason::ToolUse));
    assert_eq!(seen.len(), 10, "every SSE event forwarded to the sink");
    assert_eq!(count.load(Ordering::SeqCst), 1);
}

// ── 非串流 `generate`（互動模式與 `-p` text 走這條） ──

fn json_reply(status: u16, body: Value) -> Reply {
    (status, "application/json", body.to_string())
}

fn ok_message() -> Reply {
    json_reply(200, json!({"content": [{"type": "text", "text": "pong"}],
        "usage": {"input_tokens": 1, "output_tokens": 1}}))
}

#[tokio::test]
async fn a_non_streaming_error_body_with_http_200_is_err() {
    let body = json!({"type": "error", "error": {"type": "api_error", "message": "upstream failed"}});
    let (addr, count) = spawn_server(vec![json_reply(200, body)]).await;
    let err = model(addr).generate("hi", None).await.expect_err("error body must not be Ok");
    assert!(err.to_string().contains("API error (api_error): upstream failed"), "error: {err}");
    // D-106（REQ-168 FR-168-17）：`api_error` 尚未輸出內容時可重試；本檔策略為 2 次。
    assert_eq!(count.load(Ordering::SeqCst), 3);
}

#[tokio::test]
async fn b_non_streaming_overloaded_then_success() {
    let (addr, count) = spawn_server(vec![json_reply(200, overloaded()), ok_message()]).await;
    assert_eq!(model(addr).generate("hi", None).await.expect("retried").text, "pong");
    assert_eq!(count.load(Ordering::SeqCst), 2);
}

#[tokio::test]
async fn b_non_streaming_http_503_then_success() {
    let (addr, count) =
        spawn_server(vec![(503, "text/plain", "busy".to_string()), ok_message()]).await;
    assert_eq!(model(addr).generate("hi", None).await.expect("retried").text, "pong");
    assert_eq!(count.load(Ordering::SeqCst), 2);
}

#[tokio::test]
async fn b_non_streaming_http_500_then_success() {
    // D-106（REQ-168 FR-168-17）：所有 5xx 都重試。
    let (addr, count) = spawn_server(vec![(500, "text/plain", "boom".to_string()), ok_message()]).await;
    assert_eq!(model(addr).generate("hi", None).await.expect("retried").text, "pong");
    assert_eq!(count.load(Ordering::SeqCst), 2);
}

#[tokio::test]
async fn e_non_streaming_normal_response_unchanged() {
    let (addr, _) = spawn_server(vec![ok_message()]).await;
    let generation = model(addr).generate("hi", None).await.expect("ok");
    assert_eq!(generation.text, "pong");
    assert_eq!(generation.usage.map(|u| u.output_tokens), Some(1));
}

// ── stop_reason=max_tokens（triage 追加，D-033 驗收「驗收條件以外」第 1 項） ──

#[tokio::test]
async fn f_streaming_stop_reason_max_tokens_is_err() {
    let body = ok_sse(&[
        message_start(),
        text_delta("cut off mid sen"),
        json!({"type": "message_delta", "delta": {"stop_reason": "max_tokens"}, "usage": {"output_tokens": 4096}}),
        json!({"type": "message_stop"}),
    ]);
    let (addr, count) = spawn_server(vec![body]).await;
    let (result, _) = run(addr).await;
    let err = result.expect_err("max_tokens truncation must not be a normal answer").to_string();
    assert!(err.contains("output token maximum"), "error: {err}");
    assert!(err.contains("stop_reason=max_tokens"), "error: {err}");
    assert_eq!(count.load(Ordering::SeqCst), 1, "max_tokens is not retried");
}

#[tokio::test]
async fn f_non_streaming_stop_reason_max_tokens_is_err() {
    let body = json!({"content": [{"type": "text", "text": "且缺乏路徑限制、審計與優先級定義，"}],
        "stop_reason": "max_tokens", "usage": {"input_tokens": 1, "output_tokens": 4096}});
    let (addr, _) = spawn_server(vec![json_reply(200, body)]).await;
    let err = model(addr).generate("hi", None).await.expect_err("truncated").to_string();
    assert!(err.contains("output token maximum"), "error: {err}");
}

#[tokio::test]
async fn f_default_max_tokens_override_is_sent_in_request() {
    // 上限值取自實際送出的 payload：錯誤訊息帶出 with_default_max_tokens 的值。
    let body = json!({"content": [], "stop_reason": "max_tokens"});
    let (addr, _) = spawn_server(vec![json_reply(200, body)]).await;
    let err = model(addr)
        .with_default_max_tokens(16384)
        .generate("hi", None)
        .await
        .expect_err("truncated")
        .to_string();
    if std::env::var("OMMD_MAX_TOKENS").is_err() {
        assert!(err.contains("exceeded the 16384 output token maximum"), "error: {err}");
    }
}

#[tokio::test]
async fn f_end_turn_and_stop_sequence_unchanged() {
    for reason in ["end_turn", "stop_sequence", "tool_use"] {
        let body = json!({"content": [{"type": "text", "text": "pong"}], "stop_reason": reason});
        let (addr, _) = spawn_server(vec![json_reply(200, body)]).await;
        assert_eq!(model(addr).generate("hi", None).await.expect(reason).text, "pong");
    }
}

#[tokio::test]
async fn d_empty_content_is_ok_at_model_layer_and_rejected_by_loop() {
    // 空內容在 model 層仍回 Ok（由 agentic loop／critique 判定為錯誤，見 agent 端 d048 測試）。
    let body = json!({"content": [], "stop_reason": "end_turn"});
    let (addr, _) = spawn_server(vec![json_reply(200, body)]).await;
    let generation = model(addr).generate("hi", None).await.expect("ok");
    assert!(generation.text.is_empty() && generation.tool_calls.is_empty());
}
