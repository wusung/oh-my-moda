//! SA-031 stream-json 輸入的測試共用：主控端（管線）與依序回覆的本機模型 stub。隔離 HOME、假金鑰。
#![allow(dead_code)]

use crate::d217_support::{stub, Sandbox, STEP};
use crate::d235_support::read_request;
use serde_json::{json, Value};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

pub const STREAM: &[&str] = &["-p", "--input-format", "stream-json", "--output-format", "stream-json", "--verbose"];

#[derive(Clone)]
pub enum Reply {
    Say(&'static str),
    Call(&'static str, Value),
    /// HTTP 400。
    Fail,
    /// 等到 [`Host::release`] 才回覆文字。
    Held(&'static str),
}

pub struct Host {
    pub sandbox: Sandbox,
    port: u16,
    requests: Arc<Mutex<Vec<Value>>>,
    released: Arc<AtomicBool>,
}

fn respond(stream: &mut TcpStream, status: &str, body: &Value) {
    let body = body.to_string();
    let _ = write!(stream, "HTTP/1.1 {status}\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}", body.len());
}

fn answer(stream: &mut TcpStream, reply: Reply, n: usize, released: &AtomicBool) {
    let (content, stop) = match reply {
        Reply::Fail => {
            let error = json!({"type": "error", "error": {"type": "invalid_request_error", "message": "SA031-REJECTED"}});
            return respond(stream, "400 Bad Request", &error);
        }
        Reply::Call(name, input) => (json!([{"type": "tool_use", "id": format!("toolu_{n}"), "name": name, "input": input}]), "tool_use"),
        Reply::Say(text) => (json!([{"type": "text", "text": text}]), "end_turn"),
        Reply::Held(text) => {
            let start = Instant::now();
            while !released.load(Ordering::SeqCst) && start.elapsed() < STEP * 2 {
                std::thread::sleep(Duration::from_millis(10));
            }
            (json!([{"type": "text", "text": text}]), "end_turn")
        }
    };
    let message = json!({"id": "msg", "type": "message", "role": "assistant", "model": "stub", "content": content,
                         "stop_reason": stop, "usage": {"input_tokens": 1000, "output_tokens": 100}});
    respond(stream, "200 OK", &message);
}

impl Host {
    /// 依序回覆 `replies`，用完後一律回文字 `END`。
    pub fn new(replies: Vec<Reply>) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let (requests, released) = (Arc::new(Mutex::new(Vec::new())), Arc::new(AtomicBool::new(false)));
        let (seen, open, replies) = (Arc::clone(&requests), Arc::clone(&released), Arc::new(replies));
        std::thread::spawn(move || {
            for mut stream in listener.incoming().flatten() {
                let (seen, open, replies) = (Arc::clone(&seen), Arc::clone(&open), Arc::clone(&replies));
                std::thread::spawn(move || {
                    let Some(request) = read_request(&mut stream) else {
                        return respond(&mut stream, "404 Not Found", &json!({}));
                    };
                    let n = {
                        let mut seen = seen.lock().unwrap();
                        seen.push(request);
                        seen.len() - 1
                    };
                    answer(&mut stream, replies.get(n).cloned().unwrap_or(Reply::Say("END")), n, &open);
                });
            }
        });
        Self { sandbox: Sandbox::new(), port, requests, released }
    }

    /// 放行所有 `Held` 的回覆。
    pub fn release(&self) {
        self.released.store(true, Ordering::SeqCst);
    }

    /// 送到模型的請求。
    pub fn requests(&self) -> Vec<Value> {
        self.requests.lock().unwrap().clone()
    }

    /// 各請求中 user 與 assistant 的文字，依序。
    pub fn conversations(&self) -> Vec<Vec<String>> {
        self.requests().iter().map(said).collect()
    }

    pub fn command(&self, args: &[&str]) -> Command {
        let mut cmd = self.sandbox.command(self.port, args);
        cmd.env("CLAUDE_CODE_MAX_RETRIES", "1");
        cmd
    }

    /// 以 `STREAM` 加上 `more` 啟動，stdin 保持開啟。
    pub fn start(&self, more: &[&str]) -> Session {
        self.spawn(&[STREAM, more].concat())
    }

    pub fn spawn(&self, args: &[&str]) -> Session {
        let mut child = self.command(args).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap();
        let events = Arc::new(Mutex::new(Vec::new()));
        let (sink, stdout) = (Arc::clone(&events), child.stdout.take().unwrap());
        let reader = std::thread::spawn(move || {
            for line in BufReader::new(stdout).lines().map_while(Result::ok) {
                // stdout 每一行都必須是 JSON（NFR-031-02）；不是的話在 `finish` 顯示
                let event = serde_json::from_str(&line).unwrap_or_else(|_| json!({"type": "NOT-JSON", "line": line}));
                sink.lock().unwrap().push(event);
            }
        });
        let mut stderr = child.stderr.take().unwrap();
        let errors = std::thread::spawn(move || {
            let mut text = Vec::new();
            let _ = stderr.read_to_end(&mut text);
            String::from_utf8_lossy(&text).into_owned()
        });
        Session { stdin: child.stdin.take(), child, events, readers: Some((reader, errors)) }
    }

    /// 送出 `input` 後關閉 stdin，執行到結束。
    pub fn run(&self, more: &[&str], input: &str) -> Done {
        let mut session = self.start(more);
        session.write(input);
        session.finish()
    }
}

/// 請求中 user 與 assistant 的文字區塊，不含系統注入的提醒。
pub fn said(request: &Value) -> Vec<String> {
    let blocks = stub::blocks(request);
    let texts = blocks.iter().filter(|(role, b)| role != "system" && b["type"] == "text").filter_map(|(_, b)| b["text"].as_str());
    texts.filter(|t| !t.starts_with("<system-reminder>")).map(str::to_string).collect()
}

pub fn user(content: impl Into<Value>) -> String {
    format!("{}\n", json!({"type": "user", "message": {"role": "user", "content": content.into()}}))
}

/// 執行中的 ommd。
pub struct Session {
    child: Child,
    stdin: Option<ChildStdin>,
    events: Arc<Mutex<Vec<Value>>>,
    readers: Option<(std::thread::JoinHandle<()>, std::thread::JoinHandle<String>)>,
}

pub struct Done {
    pub code: Option<i32>,
    pub events: Vec<Value>,
    pub stderr: String,
}

impl Session {
    /// 對方已結束時忽略寫入失敗，由結束碼判斷。
    pub fn write(&mut self, text: &str) {
        let _ = self.stdin.as_mut().unwrap().write_all(text.as_bytes());
    }

    pub fn events(&self, kind: &str) -> Vec<Value> {
        of(&self.events.lock().unwrap(), kind)
    }

    #[track_caller]
    pub fn wait(&self, what: &str, ready: impl Fn(&Self) -> bool) {
        let start = Instant::now();
        while !ready(self) {
            assert!(start.elapsed() < STEP, "等不到{what}：{:#?}", self.events.lock().unwrap());
            std::thread::sleep(Duration::from_millis(10));
        }
    }

    #[track_caller]
    pub fn wait_results(&self, n: usize) {
        self.wait(&format!("第 {n} 個 result"), |s| s.events("result").len() >= n);
    }

    /// 等 ommd 讀完目前已送出的內容：控制請求依序讀取，收到回覆表示前面的訊息都已排入佇列。
    #[track_caller]
    pub fn sync(&mut self) {
        let before = self.events("control_response").len();
        self.write("{\"type\":\"control_request\",\"request_id\":\"sync\",\"request\":{\"subtype\":\"sa031\"}}\n");
        self.wait("控制請求的回覆", |s| s.events("control_response").len() > before);
    }

    pub fn interrupt(&self) {
        self.signal(libc::SIGINT);
    }

    pub fn signal(&self, signal: libc::c_int) {
        // SAFETY: 只對本測試啟動、尚未回收的子行程送訊號。
        assert_eq!(unsafe { libc::kill(self.child.id() as libc::pid_t, signal) }, 0);
    }

    /// 關閉 stdin 並等到結束。
    #[track_caller]
    pub fn finish(mut self) -> Done {
        self.stdin = None;
        self.ended()
    }

    /// 等到自行結束；stdin 保持開啟。
    #[track_caller]
    pub fn ended(mut self) -> Done {
        let start = Instant::now();
        let status = loop {
            if let Some(status) = self.child.try_wait().unwrap() {
                break status;
            }
            assert!(start.elapsed() < STEP * 2, "沒有結束：{:#?}", self.events.lock().unwrap());
            std::thread::sleep(Duration::from_millis(10));
        };
        let (reader, errors) = self.readers.take().unwrap();
        reader.join().unwrap();
        let stderr = errors.join().unwrap();
        let events = std::mem::take(&mut *self.events.lock().unwrap());
        assert!(of(&events, "NOT-JSON").is_empty(), "stdout 只能有 JSONL：{events:#?}");
        Done { code: status.code(), events, stderr }
    }
}

impl Drop for Session {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

fn of(events: &[Value], kind: &str) -> Vec<Value> {
    events.iter().filter(|e| e["type"] == kind).cloned().collect()
}

impl Done {
    pub fn of(&self, kind: &str) -> Vec<Value> {
        of(&self.events, kind)
    }

    /// 各 `result` 的 `result` 文字。
    pub fn answers(&self) -> Vec<String> {
        self.of("result").iter().map(|r| r["result"].as_str().unwrap_or_default().to_string()).collect()
    }

    /// `system/init` 的數量。
    pub fn inits(&self) -> usize {
        self.of("system").iter().filter(|e| e["subtype"] == "init").count()
    }
}
