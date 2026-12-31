//! SA-365 第 3 個 commit：Responses 協定 CLI 整合測試（AC-323-34、35，MAX_THINKING_TOKENS）。
//!
//! 回應資料沿用 `oh-my-moda-model/tests/fixtures/sa365/tools.jsonl`，以 `include_str!` 讀取，
//! 不自編事件格式。`d330_support` 的 `Stub` 不能回 Responses SSE 格式，故在本檔內另寫
//! 小型 SSE stub，不改 `d330_support` 既有行為。

#![cfg(target_os = "linux")]

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use crate::d330_support::{pong, Env, Out};
use serde_json::{json, Value};

const TOOLS_FIXTURE: &str =
    include_str!("../../oh-my-moda-model/tests/fixtures/sa365/tools.jsonl");

/// SSE stub：回傳 `tools.jsonl` 的全部事件，並記錄每個 POST 的請求本文。
struct SseStub {
    port: u16,
    posts: Arc<Mutex<Vec<Value>>>,
}

impl SseStub {
    fn start() -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let posts = Arc::new(Mutex::new(Vec::new()));
        let posts2 = Arc::clone(&posts);
        thread::spawn(move || {
            for stream in listener.incoming().flatten() {
                let posts = Arc::clone(&posts2);
                thread::spawn(move || {
                    let _ = read_request(stream);
                    let body: String = TOOLS_FIXTURE
                        .lines()
                        .filter(|l| !l.trim().is_empty())
                        .map(|l| format!("data: {l}\n\n"))
                        .collect();
                    let _ = write!(
                        stream,
                        "HTTP/1.1 200 OK\r\ncontent-type: text/event-stream\r\nconnection: close\r\ncontent-length: {}\r\n\r\n{}",
                        body.len(),
                        body
                    );
                });
            }
        });
        Self { port, posts }
    }

    fn posts(&self) -> Vec<Value> {
        self.posts.lock().unwrap().clone()
    }
}

fn read_request(mut stream: TcpStream) -> Option<(String, Value)> {
    stream.set_read_timeout(Some(Duration::from_secs(10))).ok()?;
    let (mut buf, mut tmp) = (Vec::new(), [0u8; 8192]);
    loop {
        let n = stream.read(&mut tmp).ok().filter(|n| *n > 0)?;
        buf.extend_from_slice(&tmp[..n]);
        let pos = buf.windows(4).position(|w| w == b"\r\n\r\n")?;
        let head = String::from_utf8_lossy(&buf[..pos]);
        let len = head
            .lines()
            .find_map(|l| l.to_ascii_lowercase().strip_prefix("content-length:")?.trim().parse().ok())
            .unwrap_or(0);
        if buf.len() >= pos + 4 + len {
            let body = serde_json::from_slice(&buf[pos + 4..pos + 4 + len]).unwrap_or_default();
            return Some((head.to_string(), body));
        }
    }
}

/// acme 設為 `api: responses`，且推理能力開啟。
fn acme_responses(sse: &SseStub) -> Value {
    json!({
        "alwaysThinkingEnabled": true,
        "api": "responses",
        "baseURL": format!("http://127.0.0.1:{}/v1", sse.port),
        "capabilities": {"reasoning": {"supported": true}},
    })
}

/// acme 設為 `api: responses`，但模型不寫推理能力。
fn acme_responses_no_reasoning(sse: &SseStub) -> Value {
    json!({
        "alwaysThinkingEnabled": true,
        "api": "responses",
        "baseURL": format!("http://127.0.0.1:{}/v1", sse.port),
    })
}

/// AC-323-34 對照：開啟 thinking 且模型有推理能力時，請求含 reasoning.summary: "auto"。
#[test]
fn responses_request_with_thinking_contains_summary() {
    let sse = SseStub::start();
    let env = Env::with_acme(pong, acme_responses(&sse));
    let out = env.run(
        &["--model", "acme/m1", "-p", "hi"],
        &[("MAX_THINKING_TOKENS", Some("2048"))],
        "",
    );
    assert_eq!(out.code, Some(0), "{}", out.all);
    let body = &sse.posts()[0];
    let s = body.to_string();
    assert!(s.contains("\"reasoning\""), "請求應含 reasoning：{s}");
    assert!(s.contains("\"summary\":\"auto\""), "請求應含 reasoning.summary auto：{s}");
}

// AC-323-34：關閉 thinking 時，請求不得含 reasoning（與上一項對照）。
#[test]
fn responses_request_without_thinking_omits_reasoning() {
    let sse = SseStub::start();
    let env = Env::with_acme(pong, acme_responses(&sse));
    let out = env.run(
        &["--model", "acme/m1", "-p", "hi"],
        &[("MAX_THINKING_TOKENS", Some("0"))],
        "",
    );
    assert_eq!(out.code, Some(0), "{}", out.all);
    let body = &sse.posts()[0];
    let s = body.to_string();
    assert!(!s.contains("\"reasoning\""), "關閉 thinking 時不應含 reasoning：{s}");
}

// AC-323-34：換到不寫推理能力的模型後，請求不得含舊的 reasoning。
#[test]
fn responses_switch_model_omits_reasoning() {
    let sse = SseStub::start();
    let env = Env::with_acme(pong, acme_responses_no_reasoning(&sse));
    let out = env.run(
        &["--model", "acme/m2", "-p", "hi"],
        &[("MAX_THINKING_TOKENS", Some("2048"))],
        "",
    );
    assert_eq!(out.code, Some(0), "{}", out.all);
    let body = &sse.posts()[0];
    let s = body.to_string();
    assert!(!s.contains("\"reasoning\""), "無推理能力的模型不應含 reasoning：{s}");
}

// AC-323-35：Responses 輸出不得洩漏 provider_items 與 encrypted_content。
#[test]
fn responses_output_omits_provider_items_and_encrypted_content() {
    let sse = SseStub::start();
    let env = Env::with_acme(pong, acme_responses(&sse));
    let out = env.run(
        &["--model", "acme/m1", "-p", "hi"],
        &[("MAX_THINKING_TOKENS", Some("2048"))],
        "",
    );
    assert_eq!(out.code, Some(0), "{}", out.all);
    assert!(
        !out.all.contains("provider_items"),
        "輸出不應含 provider_items：{}",
        out.all
    );
    assert!(
        !out.all.contains("ENC-SENTINEL-1"),
        "輸出不應含 encrypted_content：{}",
        out.all
    );
}

/// 切到 moda 之後，moda 收到的請求不得含 provider_items 與 encrypted_content。
#[test]
fn switch_to_moda_omits_provider_items() {
    let sse = SseStub::start();
    let env = Env::with_acme(pong, acme_responses(&sse));
    // 第一回合送到 acme（Responses）。
    let out = env.run(
        &["--model", "acme/m1", "-p", "hi"],
        &[("MAX_THINKING_TOKENS", Some("2048"))],
        "",
    );
    assert_eq!(out.code, Some(0), "{}", out.all);
    assert_eq!(sse.posts().len(), 1, "acme 應收到 1 個請求：{}", out.all);
    // 第二回合送到 moda（不帶 /，走預設）。
    let out = env.run(&["-p", "bye"], &[], "");
    assert_eq!(out.code, Some(0), "{}", out.all);
    let moda_posts: Vec<String> = env
        .moda
        .posts()
        .iter()
        .map(|b| b.to_string())
        .collect();
    let joined = moda_posts.join("\n");
    assert!(
        !joined.contains("provider_items"),
        "moda 請求不應含 provider_items：{joined}"
    );
    assert!(
        !joined.contains("encrypted_content"),
        "moda 請求不應含 encrypted_content：{joined}"
    );
}
