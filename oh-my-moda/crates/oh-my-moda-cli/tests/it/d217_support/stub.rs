//! Messages API stub 與請求內容的檢查。

use super::STEP;
use serde_json::{json, Value};
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::{Arc, Condvar, Mutex};

/// 一次回覆。
#[derive(Clone)]
pub enum Reply {
    /// 非串流 JSON。
    Json(Vec<Value>),
    /// 完整的 SSE。
    Sse(Vec<Value>),
    /// 送出這些 SSE 事件後不結束，等對方斷線。
    Stall(Vec<Value>),
    /// 送出這些 SSE 事件後直接斷線。
    Cut(Vec<Value>),
    /// HTTP 400。
    Refused,
    /// 指定的狀態碼與本文，附 `x-should-retry: false`。
    Failed(u16, String),
    /// 收到請求後直接斷線。
    Drop,
}

#[derive(Default)]
pub struct Stub {
    bodies: Mutex<Vec<Value>>,
    changed: Condvar,
}

impl Stub {
    /// 依序回覆 `replies`，用完後一律回文字 `END`。
    pub fn start(replies: Vec<Reply>) -> (Arc<Self>, u16) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let stub = Arc::new(Stub::default());
        let (shared, replies) = (stub.clone(), Arc::new(replies));
        std::thread::spawn(move || {
            for stream in listener.incoming().flatten() {
                let (shared, replies) = (shared.clone(), replies.clone());
                std::thread::spawn(move || shared.answer(stream, &replies));
            }
        });
        (stub, port)
    }

    fn answer(&self, mut stream: TcpStream, replies: &[Reply]) {
        let Some((head, body)) = read_request(&mut stream) else { return };
        if !head.starts_with("POST ") {
            let _ = stream.write_all(b"HTTP/1.1 404 Not Found\r\ncontent-length: 2\r\nconnection: close\r\n\r\n{}");
            return;
        }
        let n = {
            let mut bodies = self.bodies.lock().unwrap();
            bodies.push(serde_json::from_str(&body).unwrap());
            self.changed.notify_all();
            bodies.len() - 1
        };
        let (ctype, payload, stall) = match replies.get(n).cloned().unwrap_or_else(|| Reply::Json(vec![text("END")])) {
            Reply::Json(content) => {
                let stop = stop_reason(&content);
                let message = json!({"id": "msg", "type": "message", "role": "assistant", "model": "stub", "content": content,
                                     "stop_reason": stop, "usage": {"input_tokens": 1, "output_tokens": 1}});
                ("application/json", message.to_string(), false)
            }
            Reply::Sse(content) => ("text/event-stream", encode(&whole(&content)), false),
            Reply::Stall(events) => ("text/event-stream", encode(&events), true),
            Reply::Cut(events) => ("text/event-stream", encode(&events), false),
            Reply::Drop => return,
            Reply::Failed(status, body) => {
                let head = "content-type: application/json\r\nx-should-retry: false\r\nconnection: close";
                let _ = write!(stream, "HTTP/1.1 {status} Error\r\n{head}\r\ncontent-length: {}\r\n\r\n{body}", body.len());
                return;
            }
            Reply::Refused => {
                let error = json!({"type": "error", "error": {"type": "invalid_request_error", "message": "stub refused"}});
                let _ = write!(stream, "HTTP/1.1 400 Bad Request\r\ncontent-type: application/json\r\nconnection: close\r\n\r\n{error}");
                return;
            }
        };
        let _ = write!(stream, "HTTP/1.1 200 OK\r\ncontent-type: {ctype}\r\nconnection: close\r\n\r\n{payload}");
        if stall {
            let _ = stream.read(&mut [0u8; 1]); // 對方斷線（或 STEP 逾時）才返回
        }
    }

    /// 等到收到第 `n` 個請求，回傳其 JSON。
    pub fn request(&self, n: usize) -> Value {
        let bodies = self.bodies.lock().unwrap();
        let (bodies, wait) = self.changed.wait_timeout_while(bodies, STEP, |b| b.len() < n).unwrap();
        assert!(!wait.timed_out(), "等不到第 {n} 個請求");
        bodies[n - 1].clone()
    }

    pub fn received(&self) -> usize {
        self.bodies.lock().unwrap().len()
    }
}

fn read_request(stream: &mut TcpStream) -> Option<(String, String)> {
    stream.set_read_timeout(Some(STEP)).ok()?;
    let (mut buf, mut tmp) = (Vec::new(), [0u8; 8192]);
    loop {
        let n = stream.read(&mut tmp).ok().filter(|n| *n > 0)?;
        buf.extend_from_slice(&tmp[..n]);
        let Some(pos) = buf.windows(4).position(|w| w == b"\r\n\r\n") else { continue };
        let head = String::from_utf8_lossy(&buf[..pos]).into_owned();
        let len = head.lines().find_map(|l| l.to_ascii_lowercase().strip_prefix("content-length:")?.trim().parse().ok());
        if buf.len() >= pos + 4 + len.unwrap_or(0usize) {
            return Some((head, String::from_utf8_lossy(&buf[pos + 4..]).into_owned()));
        }
    }
}

fn stop_reason(content: &[Value]) -> &'static str {
    if content.iter().any(|c| c["type"] == "tool_use") { "tool_use" } else { "end_turn" }
}

fn encode(events: &[Value]) -> String {
    events.iter().map(|e| format!("event: {}\ndata: {e}\n\n", e["type"].as_str().unwrap())).collect()
}

pub fn message_start() -> Value {
    json!({"type": "message_start", "message": {"usage": {"input_tokens": 1, "output_tokens": 1}}})
}

fn delta(i: usize, delta: Value) -> Value {
    json!({"type": "content_block_delta", "index": i, "delta": delta})
}

/// 一個 content block 的開始與內容，不含結束。
pub fn open_block(i: usize, block: &Value) -> Vec<Value> {
    let mut start = block.clone();
    let mut deltas = Vec::new();
    match block["type"].as_str().unwrap() {
        "thinking" => {
            start = json!({"type": "thinking", "thinking": "", "signature": ""});
            deltas.push(delta(i, json!({"type": "thinking_delta", "thinking": block["thinking"]})));
            if let Some(signature) = block.get("signature") {
                deltas.push(delta(i, json!({"type": "signature_delta", "signature": signature})));
            }
        }
        "text" => {
            start["text"] = json!("");
            // 分兩段送，確認累加而不是只留最後一段。
            let all: Vec<char> = block["text"].as_str().unwrap().chars().collect();
            for part in all.chunks(all.len().div_ceil(2).max(1)) {
                deltas.push(delta(i, json!({"type": "text_delta", "text": part.iter().collect::<String>()})));
            }
        }
        _ => {
            start["input"] = json!({});
            let input = block["input"].to_string();
            deltas.push(delta(i, json!({"type": "input_json_delta", "partial_json": input})));
        }
    }
    let mut events = vec![json!({"type": "content_block_start", "index": i, "content_block": start})];
    events.append(&mut deltas);
    events
}

pub fn block(i: usize, block: &Value) -> Vec<Value> {
    let mut events = open_block(i, block);
    events.push(json!({"type": "content_block_stop", "index": i}));
    events
}

fn whole(content: &[Value]) -> Vec<Value> {
    let mut events = vec![message_start()];
    events.extend(content.iter().enumerate().flat_map(|(i, b)| block(i, b)));
    events.push(json!({"type": "message_delta", "delta": {"stop_reason": stop_reason(content)}, "usage": {"output_tokens": 2}}));
    events.push(json!({"type": "message_stop"}));
    events
}

pub fn text(t: &str) -> Value {
    json!({"type": "text", "text": t})
}

pub fn bash(id: &str, command: &str) -> Value {
    json!({"type": "tool_use", "id": id, "name": "bash", "input": {"command": command}})
}

/// 請求中所有 content block（依序，附角色）。
pub fn blocks(body: &Value) -> Vec<(String, Value)> {
    let messages = body["messages"].as_array().unwrap();
    messages
        .iter()
        .flat_map(|m| {
            let role = m["role"].as_str().unwrap().to_string();
            let content = match &m["content"] {
                Value::String(s) => vec![text(s)],
                other => other.as_array().unwrap().clone(),
            };
            content.into_iter().map(move |b| (role.clone(), b))
        })
        .collect()
}

/// 內容完全等於 `t` 的文字區塊數。
pub fn count_text(body: &Value, t: &str) -> usize {
    blocks(body).iter().filter(|(_, b)| b["type"] == "text" && b["text"] == t).count()
}

/// id 對應的工具結果文字；必須恰好一個。
pub fn result(body: &Value, id: &str) -> String {
    let found: Vec<_> = blocks(body).into_iter().filter(|(_, b)| b["tool_use_id"] == id).collect();
    assert_eq!(found.len(), 1, "{id} 的結果應恰好一個：{body:#}");
    found[0].1["content"].to_string()
}

/// 端點的規則：角色交替；每則 assistant 的 `tool_use` 都在下一則 user 訊息的開頭有同 id、同順序的結果；
/// 沒有多餘的結果；thinking 都有簽章。
pub fn assert_complete(body: &Value) {
    let messages = body["messages"].as_array().unwrap();
    let ids = |m: &Value, kind: &str, key: &str| -> Vec<String> {
        let content = m["content"].as_array().cloned().unwrap_or_default();
        content.iter().filter(|b| b["type"] == kind).map(|b| b[key].as_str().unwrap().to_string()).collect()
    };
    let mut expected: Vec<String> = Vec::new();
    for (i, m) in messages.iter().enumerate() {
        assert_eq!(m["role"], if i % 2 == 0 { "user" } else { "assistant" }, "角色須交替：{body:#}");
        let results = ids(m, "tool_result", "tool_use_id");
        assert_eq!(results, expected, "第 {i} 則訊息的工具結果：{body:#}");
        let content = m["content"].as_array().cloned().unwrap_or_default();
        assert!(content.iter().take(results.len()).all(|b| b["type"] == "tool_result"), "結果須在最前面：{body:#}");
        for b in content.iter().filter(|b| b["type"] == "thinking") {
            assert!(b["signature"].as_str().is_some_and(|s| !s.is_empty()), "thinking 沒有簽章：{body:#}");
        }
        expected = ids(m, "tool_use", "id");
    }
    assert!(expected.is_empty(), "最後的 tool_use 沒有結果：{body:#}");
}
