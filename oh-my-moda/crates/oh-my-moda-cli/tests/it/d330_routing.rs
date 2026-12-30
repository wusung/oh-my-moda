//! D-330（REQ-323 第 1a 批）：供應商接線與名稱解析整合測試。
//!
//! 驗證 `provider/model` 與純模型名稱的路由：未定義自訂供應商時行為與修改前
//! 相同（照常送 moda）；選用已定義自訂供應商時不發任何 HTTP 請求並以結束碼 1
//! 結束；`--list-models` probe 只送到 moda；每個「0 個請求」需有對照。
#![cfg(target_os = "linux")]

#[allow(dead_code)]
#[path = "d242_key_endpoint/support.rs"]
mod support;

use serde_json::json;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::Duration;
use support::Sandbox;

const MODA_KEY: &str = "FAKE-D330-ROUTE-MODA";
const ACME_KEY: &str = "FAKE-D330-ROUTE-ACME";

/// 記錄全部請求（含 GET /models）的本機 stub。`/models` 回包含 m1 的清單，
/// 讓 `--model m1`／`--model moda/m1` 通過 `validate_model_override` 的清單比對。
#[derive(Clone)]
pub struct Stub {
    port: u16,
    log: Arc<Mutex<Vec<String>>>,
}

impl Stub {
    pub fn start() -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").expect("bind stub");
        let port = listener.local_addr().unwrap().port();
        let stub = Self { port, log: Arc::default() };
        let log = Arc::clone(&stub.log);
        std::thread::spawn(move || {
            for mut stream in listener.incoming().flatten() {
                let log = Arc::clone(&log);
                std::thread::spawn(move || serve(&mut stream, &log));
            }
        });
        stub
    }
    pub fn url(&self) -> String { format!("http://127.0.0.1:{}", self.port) }
    pub fn hits(&self) -> usize { self.log.lock().unwrap().len() }
    pub fn requests(&self) -> Vec<String> { self.log.lock().unwrap().clone() }
    /// 每個請求帶的金鑰（`x-api-key` 與 `Authorization`），依收到的順序。
    pub fn keys(&self) -> Vec<String> {
        let mut keys = Vec::new();
        for request in self.requests() {
            let head = request.split("\r\n\r\n").next().unwrap_or_default().to_string();
            for line in head.lines() {
                let Some((name, value)) = line.split_once(':') else { continue };
                match name.to_ascii_lowercase().as_str() {
                    "x-api-key" => keys.push(value.trim().to_string()),
                    "authorization" => keys.push(value.trim().trim_start_matches("Bearer ").to_string()),
                    _ => {}
                }
            }
        }
        keys
    }
}

fn serve(stream: &mut TcpStream, log: &Mutex<Vec<String>>) {
    let _ = stream.set_read_timeout(Some(Duration::from_secs(10)));
    let (mut buf, mut tmp) = (Vec::new(), [0u8; 8192]);
    while let Ok(n) = stream.read(&mut tmp) {
        if n == 0 { break; }
        buf.extend_from_slice(&tmp[..n]);
        let Some(pos) = buf.windows(4).position(|w| w == b"\r\n\r\n") else { continue };
        let head = String::from_utf8_lossy(&buf[..pos]).to_ascii_lowercase();
        let len: usize = head.lines().find_map(|l| l.strip_prefix("content-length:")?.trim().parse().ok()).unwrap_or(0);
        if buf.len() >= pos + 4 + len { break; }
    }
    let request = String::from_utf8_lossy(&buf).into_owned();
    if request.is_empty() { return; }
    let (status, body) = respond(&request);
    log.lock().unwrap().push(request);
    let _ = write!(
        stream,
        "HTTP/1.1 {status}\r\ncontent-type: application/json\r\nx-should-retry: false\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}",
        body.len()
    );
}

fn respond(request: &str) -> (&'static str, String) {
    let first = request.lines().next().unwrap_or_default();
    if first.contains("/models") {
        return ("200 OK", r#"{"data":[{"id":"moda"},{"id":"m1"},{"id":"other"}]}"#.into());
    }
    if first.starts_with("GET ") {
        return ("200 OK", "file-content".into());
    }
    if first.contains("/chat/completions") {
        let body = r#"{"choices":[{"message":{"role":"assistant","content":"pong"},"finish_reason":"stop"}]}"#;
        return ("200 OK", body.into());
    }
    let text = |t: &str| {
        let body = serde_json::json!({
            "id": "m", "type": "message", "role": "assistant", "model": "moda",
            "content": [{"type": "text", "text": t}],
            "stop_reason": "end_turn", "usage": {"input_tokens": 1, "output_tokens": 1}
        });
        ("200 OK", body.to_string())
    };
    text("pong")
}

/// 建立沙盒：`define_acme` 為 true 時在 settings 定義 acme 供應商（baseURL 指向獨立
/// acme stub），並把 OMMD_BASE_URL 指向內建的 moda stub。
fn sb_with(define_acme: bool) -> (Sandbox, Stub, Option<Stub>) {
    let sb = Sandbox::new();
    let moda = Stub::start();
    let acme = if define_acme { Some(Stub::start()) } else { None };
    let settings = if let Some(a) = &acme {
        json!({
            "providers": {
                "acme": {"apiKey": ACME_KEY, "baseURL": a.url()},
                "moda": {"apiKey": MODA_KEY},
            }
        })
    } else {
        json!({"providers": {"moda": {"apiKey": MODA_KEY}}})
    };
    sb.write("home/.ommd/settings.json", &settings);
    let sb = sb.with("OMMD_BASE_URL", &moda.url());
    (sb, moda, acme)
}

fn hits_total(moda: &Stub, acme: &Option<Stub>) -> usize {
    moda.hits() + acme.as_ref().map(|a| a.hits()).unwrap_or(0)
}

#[test]
fn d330_routing_01_plain_name_is_moda() {
    // 沒定義任何自訂供應商：純模型名照常送往 moda（與修改前完全相同）。
    let (sb, moda, _acme) = sb_with(false);
    let out = sb.run(&["-p", "--model", "m1", "hi"]);
    assert_eq!(out.code, Some(0), "{}", out.stderr);
    assert!(moda.hits() >= 1, "{}", out.stderr);
    assert!(out.stdout.contains("pong"), "{}", out.stdout);
    let keys = moda.keys();
    assert!(!keys.is_empty() && keys.iter().all(|k| k == MODA_KEY), "{keys:?}");
}

#[test]
fn d330_routing_02_moda_prefix_is_moda() {
    // `moda/m1` 的 m1 屬於 moda（即便 acme 已定義），送往 moda。
    let (sb, moda, acme) = sb_with(true);
    let out = sb.run(&["-p", "--model", "moda/m1", "hi"]);
    assert_eq!(out.code, Some(0), "{}", out.stderr);
    assert!(moda.hits() >= 1, "{}", out.stderr);
    assert_eq!(acme.as_ref().unwrap().hits(), 0, "{}", out.stderr);
    assert!(out.stdout.contains("pong"), "{}", out.stdout);
    let keys = moda.keys();
    assert!(keys.iter().all(|k| k == MODA_KEY), "{keys:?}");
}

#[test]
fn d330_routing_03_default_model_is_moda() {
    // 未指定 --model 時預設 "moda"，照常送往 moda。
    let (sb, moda, acme) = sb_with(true);
    let out = sb.run(&["-p", "hi"]);
    assert_eq!(out.code, Some(0), "{}", out.stderr);
    assert!(moda.hits() >= 1, "{}", out.stderr);
    assert_eq!(acme.as_ref().unwrap().hits(), 0, "{}", out.stderr);
}

#[test]
fn d330_routing_04_list_models_probes_moda() {
    // `--list-models` probe 只送到 moda（GET /models 被記錄），不碰 acme。
    let (sb, moda, acme) = sb_with(true);
    let out = sb.run(&["--list-models"]);
    assert_eq!(out.code, Some(0), "{}", out.stderr);
    assert!(moda.hits() >= 1, "{}", out.stderr);
    assert!(
        moda.requests().iter().any(|r| r.starts_with("GET ") && r.contains("/models")),
        "no GET /models: {:?}",
        moda.requests()
    );
    assert_eq!(acme.as_ref().unwrap().hits(), 0, "{}", out.stderr);
}

#[test]
fn d330_routing_05_defined_custom_no_request() {
    // 已定義 acme：選用 acme/m1 不發任何 HTTP 請求（moda 與 acme 都是 0）。
    let (sb, moda, acme) = sb_with(true);
    let out = sb.run(&["-p", "--model", "acme/m1", "hi"]);
    assert_eq!(out.code, Some(1), "{}", out.stderr);
    assert_eq!(hits_total(&moda, &acme), 0, "{}", out.stderr);
    assert!(
        out.stderr.contains("not supported yet"),
        "stderr: {}",
        out.stderr
    );
}

#[test]
fn d330_routing_06_custom_model_hash_is_error() {
    // `acme/m1#high` 名稱解析錯誤，不發請求，結束碼 1。
    let (sb, moda, acme) = sb_with(true);
    let out = sb.run(&["-p", "--model", "acme/m1#high", "hi"]);
    assert_eq!(out.code, Some(1), "{}", out.stderr);
    assert_eq!(hits_total(&moda, &acme), 0, "{}", out.stderr);
    assert!(out.stderr.contains("#"), "stderr: {}", out.stderr);
}

#[test]
fn d330_routing_07_undefined_custom_is_error() {
    // 未定義 acme 供應商：`acme/m1` 當作預設供應商的模型名（NFR-323-03），validate
    // 清單沒此模型 → 結束碼 1，但已發送 GET /models（與已定義自訂供應商的 0 個
    // 請求形成對照）。
    let (sb, moda, _acme) = sb_with(false);
    let out = sb.run(&["-p", "--model", "acme/m1", "hi"]);
    assert_eq!(out.code, Some(1), "{}", out.stderr);
    assert!(moda.hits() >= 1, "{}", out.stderr);
    assert!(out.stderr.contains("acme/m1"), "stderr: {}", out.stderr);
}

#[test]
fn d330_routing_08_custom_key_not_leaked() {
    // 選用自訂供應商時不發請求，因此 acme 金鑰不會出現在任何請求中。
    let (sb, moda, acme) = sb_with(true);
    let out = sb.run(&["-p", "--model", "acme/m1", "hi"]);
    assert_eq!(out.code, Some(1), "{}", out.stderr);
    assert!(moda.keys().is_empty(), "moda keys: {:?}", moda.keys());
    assert!(acme.as_ref().unwrap().keys().is_empty(), "acme keys: {:?}", acme.as_ref().unwrap().keys());
}

#[test]
fn d330_routing_09_list_models_prints_models() {
    // `--list-models` 輸出 endpoint 的模型清單，且只向 moda probe（不碰 acme）。
    let (sb, moda, acme) = sb_with(true);
    let out = sb.run(&["--list-models"]);
    assert_eq!(out.code, Some(0), "{}", out.stderr);
    assert!(out.stdout.contains("m1"), "{}", out.stdout);
    assert!(out.stdout.contains("moda"), "{}", out.stdout);
    assert_eq!(acme.as_ref().unwrap().hits(), 0, "{}", out.stderr);
}

#[test]
fn d330_routing_10_list_models_skips_acme() {
    // `--list-models` 不向 acme 發任何請求。
    let (sb, moda, acme) = sb_with(true);
    let out = sb.run(&["--list-models"]);
    assert_eq!(out.code, Some(0), "{}", out.stderr);
    assert_eq!(acme.as_ref().unwrap().hits(), 0, "{}", out.stderr);
}

#[test]
fn d330_routing_11_zero_request_then_moda_recovers() {
    // 先選自訂供應商（0 個請求），再選純模型名，moda 仍正常服務（1 個請求）。
    let (sb, moda, acme) = sb_with(true);
    let o1 = sb.run(&["-p", "--model", "acme/m1", "hi"]);
    assert_eq!(o1.code, Some(1), "{}", o1.stderr);
    assert_eq!(hits_total(&moda, &acme), 0, "{}", o1.stderr);
    let o2 = sb.run(&["-p", "--model", "m1", "hi"]);
    assert_eq!(o2.code, Some(0), "{}", o2.stderr);
    assert!(moda.hits() >= 1, "{}", o2.stderr);
    assert_eq!(acme.as_ref().unwrap().hits(), 0, "{}", o2.stderr);
    assert!(o2.stdout.contains("pong"), "{}", o2.stdout);
}
