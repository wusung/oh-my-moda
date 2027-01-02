//! D-216 測試共用：可指定狀態碼、本文與放行時機的模型 stub，以及模式列的讀取。

use super::d213_support::Tui;
use serde_json::{json, Value};
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant};

const WAIT: Duration = Duration::from_secs(30);

/// 一則回應。
#[derive(Clone)]
pub struct Reply {
    status: u16,
    content_type: &'static str,
    body: String,
    /// 等 [`Stub::release`] 才送出。
    held: bool,
}

impl Reply {
    pub fn raw(status: u16, body: &str) -> Self {
        Self { status, content_type: "application/json", body: body.to_string(), held: false }
    }

    /// 帶 `error.message` 的錯誤。
    pub fn error(status: u16, message: &str) -> Self {
        Self::raw(status, &json!({"type": "error", "error": {"type": "invalid_request_error", "message": message}}).to_string())
    }

    /// HTTP 200 的串流，內容只有一個錯誤事件。
    pub fn stream_error(message: &str) -> Self {
        let event = json!({"type": "error", "error": {"type": "invalid_request_error", "message": message}});
        Self { content_type: "text/event-stream", ..Self::raw(200, &format!("event: error\ndata: {event}\n\n")) }
    }

    /// HTTP 200 的串流，送出部分文字後就結束（沒有停止事件）。
    pub fn cut_stream(text: &str) -> Self {
        let events = [
            json!({"type": "message_start", "message": {"id": "msg", "type": "message", "role": "assistant", "model": "stub",
                   "content": [], "usage": {"input_tokens": 1, "output_tokens": 1}}}),
            json!({"type": "content_block_start", "index": 0, "content_block": {"type": "text", "text": ""}}),
            json!({"type": "content_block_delta", "index": 0, "delta": {"type": "text_delta", "text": text}}),
        ];
        let body: String = events.iter().map(|e| format!("event: {}\ndata: {e}\n\n", e["type"].as_str().unwrap())).collect();
        Self { content_type: "text/event-stream", ..Self::raw(200, &body) }
    }

    pub fn text(text: &str) -> Self {
        Self::message(json!([{"type": "text", "text": text}]), "end_turn")
    }

    pub fn tool(name: &str, input: Value) -> Self {
        Self::message(json!([{"type": "tool_use", "id": "t1", "name": name, "input": input}]), "tool_use")
    }

    fn message(content: Value, stop: &str) -> Self {
        let body = json!({"id": "msg", "type": "message", "role": "assistant", "model": "stub", "content": content,
                          "stop_reason": stop, "usage": {"input_tokens": 1, "output_tokens": 1}});
        Self::raw(200, &body.to_string())
    }

    pub fn held(self) -> Self {
        Self { held: true, ..self }
    }
}

#[derive(Default)]
struct State {
    requests: Vec<String>,
    released: usize,
}

/// 第 n 個請求以 `replies[n]` 回應，用完後重複最後一則。
pub struct Stub {
    pub port: u16,
    state: Mutex<State>,
    changed: Condvar,
}

impl Stub {
    pub fn start(replies: Vec<Reply>) -> Arc<Self> {
        Self::start_with(move |n, _| replies[n.min(replies.len() - 1)].clone())
    }

    /// `reply`：依請求的序號與本文決定回應。
    pub fn start_with(reply: impl Fn(usize, &str) -> Reply + Send + Sync + 'static) -> Arc<Self> {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let stub = Arc::new(Self { port, state: Mutex::default(), changed: Condvar::new() });
        let (shared, reply) = (stub.clone(), Arc::new(reply));
        std::thread::spawn(move || {
            for stream in listener.incoming().flatten() {
                let (shared, reply) = (shared.clone(), reply.clone());
                std::thread::spawn(move || shared.serve(stream, &*reply));
            }
        });
        stub
    }

    fn serve(&self, mut stream: TcpStream, reply: &dyn Fn(usize, &str) -> Reply) {
        let Some((head, body)) = read_request(&mut stream) else { return };
        let answer = if head.starts_with("POST ") {
            let mut state = self.state.lock().unwrap();
            let n = state.requests.len();
            state.requests.push(body.clone());
            self.changed.notify_all();
            let answer = reply(n, &body);
            if answer.held {
                drop(self.changed.wait_timeout_while(state, WAIT * 2, |s| s.released <= n).unwrap());
            }
            answer
        } else {
            Reply::raw(404, "{}")
        };
        let _ = write!(
            stream,
            "HTTP/1.1 {} Stub\r\ncontent-type: {}\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{}",
            answer.status,
            answer.content_type,
            answer.body.len(),
            answer.body
        );
    }

    /// 放行已收到的請求。
    pub fn release(&self) {
        let mut state = self.state.lock().unwrap();
        state.released = state.requests.len();
        self.changed.notify_all();
    }

    /// 等到收到第 `n` 個請求（由 1 起算）。
    pub fn wait_request(&self, n: usize) {
        let state = self.state.lock().unwrap();
        let (state, wait) = self.changed.wait_timeout_while(state, WAIT, |s| s.requests.len() < n).unwrap();
        drop(state);
        assert!(!wait.timed_out(), "等不到第 {n} 個請求");
    }

    pub fn count(&self) -> usize {
        self.state.lock().unwrap().requests.len()
    }
}

fn read_request(stream: &mut TcpStream) -> Option<(String, String)> {
    stream.set_read_timeout(Some(WAIT)).ok()?;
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

/// 模式列：最後一個非空白列；結尾空白已去除。
pub fn mode_row(tui: &Tui) -> String {
    tui.screen().rows().iter().rev().find(|r| !r.trim().is_empty()).map(|r| r.trim_end().to_string()).unwrap_or_default()
}

/// 等到模式列恰為 `want`。
pub fn wait_mode(tui: &Tui, want: &str) {
    wait_mode_by(tui, want, |row| row == want);
}

pub fn wait_mode_by(tui: &Tui, what: &str, ok: impl Fn(&str) -> bool) -> String {
    let start = Instant::now();
    loop {
        let row = mode_row(tui);
        if ok(&row) {
            return row;
        }
        assert!(start.elapsed() < WAIT, "模式列應為 {what:?}，實際 {row:?}；畫面：\n{}", tui.screen().rows().join("\n"));
        std::thread::sleep(Duration::from_millis(30));
    }
}
