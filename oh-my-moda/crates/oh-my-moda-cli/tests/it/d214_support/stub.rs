//! 分段回覆的 Messages API stub。

use crate::d217_support::stub::{message_start, text};
use crate::d217_support::STEP;
use serde_json::{json, Value};
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::{Arc, Condvar, Mutex};
use std::time::Duration;

#[derive(Clone)]
pub enum Step {
    Text(String),
    Tool(Value),
    /// 等測試呼叫 [`Stub::release`]。
    Gate,
    Pause(u64),
    /// 串流中的錯誤事件，之後結束。
    Error(&'static str, &'static str),
    /// 直接斷線。
    Cut,
    /// 不再送出任何內容，等對方斷線。
    Stall,
}

#[derive(Clone)]
pub enum Reply {
    /// 一次送完的 JSON，不經過串流。
    Whole(String),
    Stream(Vec<Step>),
    /// 同 `Stream`，但位元組以隨機長度分段寫出（會切開 UTF-8 字元）。
    Shredded(Vec<Step>, u64),
}

/// 固定種子的亂數（xorshift）。
pub struct Random(pub u64);

impl Random {
    pub fn below(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % n as u64) as usize
    }
}

#[derive(Default)]
struct State {
    released: usize,
    passed: usize,
    /// `start_split`：主會話請求已取幾個回覆。
    main_passed: usize,
    /// `start_split`：子代理請求已取幾個回覆。
    sub_passed: usize,
    requests: Vec<Value>,
}

#[derive(Default)]
pub struct Stub {
    state: Mutex<State>,
    changed: Condvar,
}

impl Stub {
    /// 依序回覆 `replies`，用完後回文字 `END`。
    pub fn start(replies: Vec<Reply>) -> (Arc<Self>, u16) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let stub = Arc::new(Self::default());
        let shared = stub.clone();
        std::thread::spawn(move || {
            for stream in listener.incoming().flatten() {
                let (shared, replies) = (shared.clone(), replies.clone());
                std::thread::spawn(move || shared.answer(stream, &replies));
            }
        });
        (stub, port)
    }

    /// 依序回覆 `replies`，並將含 `marker` 的子代理請求導向 `sub`，其餘導向 `main`。
    /// 兩邊各自計數，用完都回 `END`。不改 `start` 的行為。
    pub fn start_split(main: Vec<Reply>, sub: Vec<Reply>, marker: &'static str) -> (Arc<Self>, u16) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let stub = Arc::new(Self::default());
        let shared = stub.clone();
        let main_ref = Arc::new(Mutex::new(main));
        let sub_ref = Arc::new(Mutex::new(sub));
        let marker = marker.to_string();
        std::thread::spawn(move || {
            for stream in listener.incoming().flatten() {
                let (shared, main_ref, sub_ref, marker) =
                    (shared.clone(), main_ref.clone(), sub_ref.clone(), marker.clone());
                std::thread::spawn(move || {
                    shared.answer_split(stream, &main_ref, &sub_ref, &marker)
                });
            }
        });
        (stub, port)
    }

    /// 放行下一個 [`Step::Gate`]。
    pub fn release(&self) {
        self.state.lock().unwrap().released += 1;
        self.changed.notify_all();
    }

    pub fn requests(&self) -> Vec<Value> {
        self.state.lock().unwrap().requests.clone()
    }

    fn gate(&self) {
        let state = self.state.lock().unwrap();
        let (mut state, wait) =
            self.changed.wait_timeout_while(state, STEP, |s| s.released <= s.passed).unwrap();
        assert!(!wait.timed_out(), "測試沒有放行");
        state.passed += 1;
    }

    fn answer(&self, mut stream: TcpStream, replies: &[Reply]) {
        let Some(body) = read_request(&mut stream) else { return };
        let n = {
            let mut state = self.state.lock().unwrap();
            state.requests.push(body);
            state.requests.len() - 1
        };
        // 對方可能已中斷連線，寫入失敗不是測試錯誤。
        let _ = match replies.get(n).cloned().unwrap_or(Reply::Whole("END".into())) {
            Reply::Whole(reply) => whole(&mut stream, &reply),
            Reply::Stream(steps) => self.stream(&mut stream, &steps, None),
            Reply::Shredded(steps, seed) => self.stream(&mut stream, &steps, Some(Random(seed))),
        };
    }

    /// `start_split` 用：依 `messages[0]` 是否含 `marker`，從 `main` 或 `sub` 取回覆。
    fn answer_split(
        &self,
        mut stream: TcpStream,
        main: &Mutex<Vec<Reply>>,
        sub: &Mutex<Vec<Reply>>,
        marker: &str,
    ) {
        let Some(body) = read_request(&mut stream) else { return };
        let is_sub = body
            .get("messages")
            .and_then(|m| m.as_array())
            .and_then(|arr| arr.first())
            .is_some_and(|m| m.to_string().contains(marker));
        let n = {
            let mut state = self.state.lock().unwrap();
            state.requests.push(body.clone());
            if is_sub {
                state.sub_passed += 1;
                state.sub_passed - 1
            } else {
                state.main_passed += 1;
                state.main_passed - 1
            }
        };
        let replies = if is_sub {
            sub.lock().unwrap().clone()
        } else {
            main.lock().unwrap().clone()
        };
        let _ = match replies.get(n).cloned().unwrap_or(Reply::Whole("END".into())) {
            Reply::Whole(reply) => whole(&mut stream, &reply),
            Reply::Stream(steps) => self.stream(&mut stream, &steps, None),
            Reply::Shredded(steps, seed) => self.stream(&mut stream, &steps, Some(Random(seed))),
        };
    }

    fn stream(&self, to: &mut TcpStream, steps: &[Step], mut shred: Option<Random>) -> std::io::Result<()> {
        to.set_nodelay(true)?;
        to.write_all(b"HTTP/1.1 200 OK\r\ncontent-type: text/event-stream\r\nconnection: close\r\n\r\n")?;
        let mut send = |to: &mut TcpStream, event: Value| {
            let event = format!("event: {}\ndata: {event}\n\n", event["type"].as_str().unwrap()).into_bytes();
            let Some(random) = shred.as_mut() else { return to.write_all(&event) };
            let mut rest = &event[..];
            while !rest.is_empty() {
                let (piece, after) = rest.split_at((1 + random.below(120)).min(rest.len()));
                to.write_all(piece)?;
                rest = after;
            }
            Ok(())
        };
        send(to, message_start())?;
        send(to, json!({"type": "content_block_start", "index": 0, "content_block": text("")}))?;
        let mut tools = 0;
        for step in steps {
            match step {
                Step::Text(t) => {
                    send(to, json!({"type": "content_block_delta", "index": 0, "delta": {"type": "text_delta", "text": t}}))?
                }
                Step::Tool(tool) => {
                    tools += 1;
                    let mut start = tool.clone();
                    let input = std::mem::replace(&mut start["input"], json!({})).to_string();
                    send(to, json!({"type": "content_block_start", "index": tools, "content_block": start}))?;
                    let delta = json!({"type": "input_json_delta", "partial_json": input});
                    send(to, json!({"type": "content_block_delta", "index": tools, "delta": delta}))?;
                }
                Step::Gate => self.gate(),
                Step::Pause(ms) => std::thread::sleep(Duration::from_millis(*ms)),
                Step::Error(kind, message) => {
                    return send(to, json!({"type": "error", "error": {"type": kind, "message": message}}));
                }
                Step::Cut => return Ok(()),
                Step::Stall => return to.read(&mut [0]).map(|_| ()),
            }
        }
        let stop = if tools > 0 { "tool_use" } else { "end_turn" };
        send(to, json!({"type": "message_delta", "delta": {"stop_reason": stop}, "usage": {"output_tokens": 2}}))?;
        send(to, json!({"type": "message_stop"}))
    }
}

fn whole(to: &mut TcpStream, reply: &str) -> std::io::Result<()> {
    let body = json!({"id": "msg", "type": "message", "role": "assistant", "model": "stub", "content": [text(reply)],
                      "stop_reason": "end_turn", "usage": {"input_tokens": 1, "output_tokens": 1}});
    write!(to, "HTTP/1.1 200 OK\r\ncontent-type: application/json\r\nconnection: close\r\n\r\n{body}")
}

/// 讀一個請求；不是 POST 時回 404。
fn read_request(stream: &mut TcpStream) -> Option<Value> {
    stream.set_read_timeout(Some(STEP)).ok()?;
    let (mut buf, mut tmp) = (Vec::new(), [0u8; 65536]);
    loop {
        let n = stream.read(&mut tmp).ok().filter(|n| *n > 0)?;
        buf.extend_from_slice(&tmp[..n]);
        let Some(pos) = buf.windows(4).position(|w| w == b"\r\n\r\n") else { continue };
        let head = String::from_utf8_lossy(&buf[..pos]).to_ascii_lowercase();
        if !head.starts_with("post ") {
            let _ = stream.write_all(b"HTTP/1.1 404 Not Found\r\ncontent-length: 2\r\nconnection: close\r\n\r\n{}");
            return None;
        }
        let len: usize = head.lines().find_map(|l| l.strip_prefix("content-length:")?.trim().parse().ok())?;
        if buf.len() >= pos + 4 + len {
            return serde_json::from_slice(&buf[pos + 4..]).ok();
        }
    }
}
