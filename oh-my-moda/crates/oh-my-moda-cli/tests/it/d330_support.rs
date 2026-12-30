//! D-330 測試共用的假伺服器：記錄每個請求（含 `GET /models`）的標頭與本文。

use serde_json::{json, Value};
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::{Arc, Mutex};
use std::time::Duration;

/// 依請求本文回覆（狀態碼, content）。
pub type Answer = fn(&Value) -> (u16, Value);

pub fn text(t: &str) -> (u16, Value) {
    (200, json!([{"type": "text", "text": t}]))
}

pub fn tool(name: &str, input: Value) -> (u16, Value) {
    (200, json!([{"type": "tool_use", "id": "toolu_1", "name": name, "input": input}]))
}

pub fn pong(_: &Value) -> (u16, Value) {
    text("PONG")
}

pub struct Stub {
    pub port: u16,
    /// 每個請求的標頭區（第一行是請求行）與本文；沒有本文時為 `null`。
    log: Arc<Mutex<Vec<(String, Value)>>>,
}

impl Stub {
    /// Anthropic 格式，扮演 moda。
    pub fn start(answer: Answer) -> Self {
        Self::serve(answer, false)
    }

    /// Chat Completions 格式，扮演自訂供應商。
    pub fn chat(answer: Answer) -> Self {
        Self::serve(answer, true)
    }

    fn serve(answer: Answer, chat: bool) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let stub = Self { port: listener.local_addr().unwrap().port(), log: Arc::default() };
        let log = Arc::clone(&stub.log);
        std::thread::spawn(move || {
            for stream in listener.incoming().flatten() {
                let log = Arc::clone(&log);
                std::thread::spawn(move || respond(stream, &log, answer, chat));
            }
        });
        stub
    }

    pub fn hits(&self) -> usize {
        self.log.lock().unwrap().len()
    }

    /// 所有請求的標頭區。
    pub fn heads(&self) -> Vec<String> {
        self.log.lock().unwrap().iter().map(|(head, _)| head.clone()).collect()
    }

    /// 模型請求的本文，依收到的順序。
    pub fn posts(&self) -> Vec<Value> {
        self.log.lock().unwrap().iter().filter(|(line, _)| line.starts_with("POST ")).map(|(_, body)| body.clone()).collect()
    }

    pub fn models(&self) -> Vec<String> {
        self.posts().iter().map(|body| body["model"].as_str().unwrap_or_default().to_string()).collect()
    }
}

fn read_request(stream: &mut TcpStream) -> Option<(String, Value)> {
    stream.set_read_timeout(Some(Duration::from_secs(10))).ok()?;
    let (mut buf, mut tmp) = (Vec::new(), [0u8; 8192]);
    loop {
        let n = stream.read(&mut tmp).ok().filter(|n| *n > 0)?;
        buf.extend_from_slice(&tmp[..n]);
        let Some(pos) = buf.windows(4).position(|w| w == b"\r\n\r\n") else { continue };
        let head = String::from_utf8_lossy(&buf[..pos]).into_owned();
        let len = head.lines().find_map(|l| l.to_ascii_lowercase().strip_prefix("content-length:")?.trim().parse().ok());
        if buf.len() >= pos + 4 + len.unwrap_or(0usize) {
            return Some((head, serde_json::from_slice(&buf[pos + 4..]).unwrap_or_default()));
        }
    }
}

/// 回覆區塊轉成 Chat Completions 的完整回應。
fn completion(content: &Value) -> Value {
    let block = &content[0];
    let (message, reason) = if block["type"] == "tool_use" {
        let function = json!({"name": block["name"], "arguments": block["input"].to_string()});
        (json!({"role": "assistant", "content": null, "tool_calls": [{"index": 0, "id": "call_1", "type": "function", "function": function}]}), "tool_calls")
    } else {
        (json!({"role": "assistant", "content": block["text"]}), "stop")
    };
    json!({"id": "c", "object": "chat.completion", "model": "stub", "usage": {"prompt_tokens": 1, "completion_tokens": 1},
        "choices": [{"index": 0, "message": message, "finish_reason": reason}]})
}

fn respond(mut stream: TcpStream, log: &Mutex<Vec<(String, Value)>>, answer: Answer, chat: bool) {
    let Some((line, body)) = read_request(&mut stream) else { return };
    let (status, reply) = if line.starts_with("GET ") {
        (200, json!({"data": [{"id": "stub"}, {"id": "m1"}, {"id": "m2"}]}))
    } else {
        let (status, content) = answer(&body);
        let stop = if content[0]["type"] == "tool_use" { "tool_use" } else { "end_turn" };
        let body = if chat { completion(&content) } else { json!({"id": "msg", "type": "message", "role": "assistant", "model": "stub", "content": content,
            "stop_reason": stop, "usage": {"input_tokens": 1, "output_tokens": 1}}) };
        (status, body)
    };
    log.lock().unwrap().push((line, body));
    let reply = reply.to_string();
    let _ = write!(
        stream,
        "HTTP/1.1 {status} X\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{reply}",
        reply.len()
    );
}
