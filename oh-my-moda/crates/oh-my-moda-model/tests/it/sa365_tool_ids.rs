//! SA-365 3c：送回 moda 時整理工具呼叫 id（REQ-323）。
//! 歷史含 `functions.Read:0` 的 `tool_calls` 與 `tool` 訊息，送出前整理。

use oh_my_moda_model::anthropic::AnthropicModel;
use oh_my_moda_model::traits::Model;
use serde_json::{json, Value};
use std::sync::{Arc, Mutex};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;

/// 本地假伺服器：記錄每個 POST 請求的本文，回一則合法的 Anthropic 回應。
async fn serve() -> (String, Arc<Mutex<Vec<String>>>) {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let requests: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
    let r = requests.clone();
    let body = json!({"type": "message", "role": "assistant", "content": [{"type": "text", "text": "ok"}], "stop_reason": "end_turn", "usage": {"input_tokens": 1, "output_tokens": 1}}).to_string();
    tokio::spawn(async move {
        while let Ok((mut sock, _)) = listener.accept().await {
            let (mut buf, mut tmp) = (Vec::new(), [0u8; 8192]);
            loop {
                let n = sock.read(&mut tmp).await.unwrap();
                if n == 0 {
                    break;
                }
                buf.extend_from_slice(&tmp[..n]);
                let text = String::from_utf8_lossy(&buf);
                if let Some((sep_start, _)) = text.match_indices("\r\n\r\n").next() {
                    let head = &text[..sep_start];
                    let len: usize = head
                        .lines()
                        .filter_map(|l| {
                            let s = l.to_ascii_lowercase();
                            s.strip_prefix("content-length:").and_then(|v| v.trim().parse().ok())
                        })
                        .next()
                        .unwrap_or(0);
                    let body_start = sep_start + 4;
                    if buf.len() >= body_start + len {
                        break;
                    }
                }
            }
            let text = String::from_utf8_lossy(&buf);
            if let Some((_, b)) = text.split_once("\r\n\r\n") {
                r.lock().unwrap().push(b.to_string());
            }
            let reply = format!(
                "HTTP/1.1 200 X\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{}",
                body.len(),
                body
            );
            let _ = sock.write_all(reply.as_bytes()).await;
        }
    });
    (format!("http://{addr}"), requests)
}

fn find_tool_use(messages: &[Value]) -> Option<&Value> {
    messages.iter().find_map(|m| {
        m.get("content")
            .and_then(Value::as_array)
            .and_then(|arr| arr.iter().find(|b| b.get("type").and_then(Value::as_str) == Some("tool_use")))
    })
}

fn find_tool_result(messages: &[Value]) -> Option<&Value> {
    messages.iter().find_map(|m| {
        m.get("content")
            .and_then(Value::as_array)
            .and_then(|arr| arr.iter().find(|b| b.get("type").and_then(Value::as_str) == Some("tool_result")))
    })
}

#[tokio::test]
async fn portable_tool_ids_are_sanitized() {
    let (url, requests) = serve().await;
    let model = AnthropicModel::new(url, Some("test-key".into()), "test-model".into())
        .with_default_max_tokens(32_000)
        .with_portable_tool_ids(true);
    let prompt = json!([
        {"role": "user", "content": "hi"},
        {"role": "assistant", "content": "", "tool_calls": [{"id": "functions.Read:0", "type": "function", "function": {"name": "Read", "arguments": "{}"}}]},
        {"role": "tool", "tool_call_id": "functions.Read:0", "content": "boom", "is_error": true}
    ])
    .to_string();
    model.generate(&prompt, None).await.unwrap();
    let body = requests.lock().unwrap().remove(0);
    let v: Value = serde_json::from_str(&body).unwrap();
    let messages = v["messages"].as_array().unwrap();
    let tu = find_tool_use(messages).expect("tool_use");
    let tr = find_tool_result(messages).expect("tool_result");
    assert_eq!(tu["id"], "functions_x2e_Read_x3a_0", "{body}");
    assert_eq!(tr["tool_use_id"], "functions_x2e_Read_x3a_0", "{body}");
    assert_eq!(tu["id"], tr["tool_use_id"], "{body}");
}

#[tokio::test]
async fn without_portable_tool_ids_keeps_original_ids() {
    let (url, requests) = serve().await;
    let model = AnthropicModel::new(url, Some("test-key".into()), "test-model".into())
        .with_default_max_tokens(32_000);
    let prompt = json!([
        {"role": "user", "content": "hi"},
        {"role": "assistant", "content": "", "tool_calls": [{"id": "functions.Read:0", "type": "function", "function": {"name": "Read", "arguments": "{}"}}]},
        {"role": "tool", "tool_call_id": "functions.Read:0", "content": "boom", "is_error": true}
    ])
    .to_string();
    model.generate(&prompt, None).await.unwrap();
    let body = requests.lock().unwrap().remove(0);
    let v: Value = serde_json::from_str(&body).unwrap();
    let messages = v["messages"].as_array().unwrap();
    let tu = find_tool_use(messages).expect("tool_use");
    let tr = find_tool_result(messages).expect("tool_result");
    assert_eq!(tu["id"], "functions.Read:0", "{body}");
    assert_eq!(tr["tool_use_id"], "functions.Read:0", "{body}");
}
