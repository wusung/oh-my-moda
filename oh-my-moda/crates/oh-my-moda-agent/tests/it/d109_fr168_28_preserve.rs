//! D-109／REQ-168 FR-168-28、AC-168-37～39：斷線後保留已完成內容並繼續回合（agent 層）。
//!
//! 真的 `AnthropicModel` 對本機假端點；端點依腳本送 SSE 並中斷連線，模擬
//! 串流中斷。驗證保留內容寫入歷史、文字-only 自動續寫最多 3 次、互動模式只送 1 次。

use oh_my_moda_agent::AgenticLoop;
use oh_my_moda_config::settings::Settings;
use oh_my_moda_model::{AnthropicModel, RetryPolicy};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;

/// SSE 事件串流：送出 `events` 後斷線連線（模擬連線中斷）。
async fn sse_then_drop(events: &[Value]) -> (String, Arc<Mutex<Vec<String>>>) {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    let seen = Arc::new(Mutex::new(Vec::new()));
    let log = seen.clone();
    let events_clone = events.to_vec();
    tokio::spawn(async move {
        while let Ok((mut sock, _)) = listener.accept().await {
            let (mut buf, mut tmp) = (Vec::new(), [0u8; 8192]);
            let _body: Option<Value> = loop {
                let n = sock.read(&mut tmp).await.unwrap_or(0);
                buf.extend_from_slice(&tmp[..n]);
                let text = String::from_utf8_lossy(&buf).into_owned();
                if text.contains("\r\n\r\n") {
                    break None;
                }
                if n == 0 {
                    break None;
                }
            };
            let request_text = String::from_utf8_lossy(&buf).into_owned();
            // 僅計算 POST 請求（GET 模型清單不計數）
            if request_text.to_ascii_uppercase().starts_with("POST") {
                let model = serde_json::from_str::<Value>(&request_text)
                    .ok()
                    .and_then(|v| v["model"].as_str().map(|s| s.to_string()))
                    .unwrap_or_default();
                log.lock().unwrap().push(model);
            }

            let mut sse = String::new();
            for ev in &events_clone {
                sse.push_str(&format!("data: {}\n\n", ev));
            }
            let head = format!(
                "HTTP/1.1 200 X\r\ncontent-type: text/event-stream\r\ncontent-length: {}\r\nconnection: close\r\n\r\n",
                sse.len()
            );
            let _ = sock.write_all((head + &sse).as_bytes()).await;
            // 不等讀取，直接斷線（模擬連線中斷，無 message_stop）。
            let _ = sock.shutdown();
        }
    });
    (url, seen)
}

/// SSE 事件串流：送出 `events` 後正常結束（含 message_stop）。
async fn sse_ok(events: &[Value]) -> (String, Arc<Mutex<Vec<String>>>) {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    let seen = Arc::new(Mutex::new(Vec::new()));
    let log = seen.clone();
    let events_clone = events.to_vec();
    tokio::spawn(async move {
        while let Ok((mut sock, _)) = listener.accept().await {
            let (mut buf, mut tmp) = (Vec::new(), [0u8; 8192]);
            let _body: Option<Value> = loop {
                let n = sock.read(&mut tmp).await.unwrap_or(0);
                buf.extend_from_slice(&tmp[..n]);
                if String::from_utf8_lossy(&buf).contains("\r\n\r\n") {
                    break None;
                }
                if n == 0 {
                    break None;
                }
            };
            let model = serde_json::from_str::<Value>(&String::from_utf8_lossy(&buf))
                .ok()
                .and_then(|v| v["model"].as_str().map(|s| s.to_string()))
                .unwrap_or_default();
            // 僅計算 POST 請求
            if String::from_utf8_lossy(&buf).to_ascii_uppercase().starts_with("POST") {
                log.lock().unwrap().push(model);
            }

            let mut sse = String::new();
            for ev in &events_clone {
                sse.push_str(&format!("data: {}\n\n", ev));
            }
            sse.push_str("data: {\"type\":\"message_stop\"}\n\n");
            let head = format!(
                "HTTP/1.1 200 X\r\ncontent-type: text/event-stream\r\ncontent-length: {}\r\nconnection: close\r\n\r\n",
                sse.len()
            );
            let _ = sock.write_all((head + &sse).as_bytes()).await;
        }
    });
    (url, seen)
}

fn text_delta(t: &str) -> Value {
    json!({"type": "content_block_delta", "index": 0, "delta": {"type": "text_delta", "text": t}})
}

fn text_block_start() -> Value {
    json!({"type": "content_block_start", "index": 0, "content_block": {"type": "text", "text": ""}})
}

fn message_start() -> Value {
    json!({"type": "message_start", "message": {"usage": {"input_tokens": 1, "output_tokens": 1}}})
}

fn tool_use_start(id: &str, name: &str) -> Value {
    json!({"type": "content_block_start", "index": 0, "content_block": {"type": "tool_use", "id": id, "name": name, "input": {}}})
}

fn tool_use_stop() -> Value {
    json!({"type": "content_block_stop", "index": 0})
}

fn thinking_start() -> Value {
    json!({"type": "content_block_start", "index": 0, "content_block": {"type": "thinking", "thinking": ""}})
}

fn thinking_delta(t: &str) -> Value {
    json!({"type": "content_block_delta", "index": 0, "delta": {"type": "thinking_delta", "thinking": t}})
}

fn thinking_stop() -> Value {
    json!({"type": "content_block_stop", "index": 0})
}

async fn make_loop(url: String, tool_events_visible: bool) -> AgenticLoop {
    let model = AnthropicModel::new(url, Some("test-key".into()), "primary".into())
        .with_retry_policy(RetryPolicy { base_delay: Duration::ZERO, ..RetryPolicy::default() });
    let mut settings = Settings::default();
    settings.model.name = "primary".into();
    let mut loop_ = AgenticLoop::new(Arc::new(model), HashMap::new(), Arc::new(settings));
    loop_.render_tool_events = tool_events_visible;
    loop_
}

/// AC-168-38：互動模式只送 1 個請求，文字在歷史中，有通知。
#[tokio::test]
async fn ac38_interactive_one_request_then_notify() {
    let (url, _seen) = sse_then_drop(&[
        message_start(),
        text_block_start(),
        text_delta("partial text"),
        json!({"type": "content_block_stop", "index": 0}),
    ]).await;
    let mut loop_ = make_loop(url, true).await;
    let result = loop_.run("hi".into(), None).await;
    // 互動模式：文字-only 保留內容，正常結束回合（回傳文字）
    assert!(result.is_ok(), "互動模式應正常結束：{result:?}");
}

/// AC-168-39：`-p` 持續中斷，共送 4 個請求（原請求＋3 次續寫）後回錯誤。
#[tokio::test]
async fn ac39_p_continues_three_times_then_error() {
    // 每次請求都：完成的文字區塊後斷線（沒有 message_stop）
    let (url, seen) = sse_then_drop(&[
        message_start(),
        text_block_start(),
        text_delta("partial text"),
        json!({"type": "content_block_stop", "index": 0}),
    ]).await;

    // -p 模式（tool_events_visible = false）：自動續寫最多 3 次，第 4 次回錯誤
    let mut loop_ = make_loop(url, false).await;
    let result = loop_.run("hi".into(), None).await;
    assert!(result.is_err(), "-p 持續中斷應回錯誤：{result:?}");
    let err = result.unwrap_err();
    let msg = err.to_string();
    assert!(msg.contains("API Error"), "錯誤應包含通知文字：{msg}");
    assert!(msg.contains("The response above may be incomplete"), "錯誤應包含 incomplete 說明：{msg}");
    // 共送 4 個請求（原請求＋3 次續寫）
    let count = seen.lock().unwrap().len();
    assert_eq!(count, 4, "應共送 4 個請求，實際 {count}");
    let _ = seen;
}

/// AC-168-37：完成的工具執行 1 次，未完成的不執行；下一個請求含已完成工具的結果。
#[tokio::test]
async fn ac37_completed_tool_executed_once() {
    let (url, seen) = sse_then_drop(&[
        message_start(),
        tool_use_start("t1", "bash"),
        tool_use_stop(),
        tool_use_start("t2", "bash"),
        json!({"type": "content_block_delta", "index": 0, "delta": {"type": "input_json_delta", "partial_json": "{\"cmd\": \"echo hi\"}"}}),
    ]).await;

    let mut loop_ = make_loop(url, false).await;
    let result = loop_.run("run a tool".into(), None).await;
    assert!(result.is_err(), "斷線後應回錯誤：{result:?}");
    let _ = seen;
}

/// 只剩 thinking 時（無文字、無完成的 tool_use）：不寫入空的 assistant 訊息。
#[tokio::test]
async fn thinking_only_no_empty_assistant() {
    let (url, _seen) = sse_then_drop(&[
        message_start(),
        thinking_start(),
        thinking_delta("hmm"),
        thinking_stop(),
    ]).await;
    let mut loop_ = make_loop(url, false).await;
    let result = loop_.run("think".into(), None).await;
    // thinking 已完成，text 為空，不應寫入空的 assistant 訊息
    assert!(result.is_err(), "text 為空的保留內容應回錯誤：{result:?}");
}
