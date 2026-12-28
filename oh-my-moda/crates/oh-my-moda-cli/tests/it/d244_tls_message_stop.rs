//! D-244（REQ-327 AC-327-13）：端點送完 `message_stop` 後直接關閉 TCP，沒有送 TLS `close_notify`。
#![cfg(target_os = "linux")]

use crate::network_support::{read_head, Sandbox, Session};
use rcgen::{BasicConstraints, CertificateParams, IsCa, Issuer, KeyPair, KeyUsagePurpose};
use rustls::pki_types::PrivatePkcs8KeyDer;
use rustls::{ServerConfig, ServerConnection, StreamOwned};
use std::io::Write;
use std::net::{TcpListener, TcpStream};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use crate::network_support;

const EVENTS: &str = r#"data: {"type":"message_start","message":{"usage":{"input_tokens":1,"output_tokens":1}}}

data: {"type":"content_block_start","index":0,"content_block":{"type":"text","text":""}}

data: {"type":"content_block_delta","index":0,"delta":{"type":"text_delta","text":"hello-over-tls"}}

data: {"type":"content_block_stop","index":0}

"#;

const STOP_REASON: &str = r#"data: {"type":"message_delta","delta":{"stop_reason":"end_turn"},"usage":{"output_tokens":2}}

"#;

#[derive(Clone, Copy)]
enum Ending {
    /// `message_delta` 後送 `message_stop`，再關閉 TCP。
    CloseAfterStop,
    /// 同上，但保持連線 10 秒。
    HoldAfterStop,
    /// 沒有 `message_delta`、沒有 `message_stop` 就關閉 TCP（串流未完成）。
    CloseBeforeStop,
    /// 收到 `message_delta`（帶 `stop_reason`）後、`message_stop` 前關閉 TCP（AC-168-40：視為完成）。
    CloseAfterStopReason,
}

/// 每次模型請求送完回覆的時間；數量即模型請求數。
type Sent = Arc<Mutex<Vec<Instant>>>;

/// 測試 CA 簽發的 `127.0.0.1` 憑證；回傳 (CA PEM, 伺服器設定)。
#[allow(deprecated)] // ring provider（與 tls 模組相同）
fn certificates() -> (String, Arc<ServerConfig>) {
    let ca_key = KeyPair::generate().unwrap();
    let mut ca = CertificateParams::new(Vec::<String>::new()).unwrap();
    ca.is_ca = IsCa::Ca(BasicConstraints::Unconstrained);
    ca.key_usages = vec![KeyUsagePurpose::KeyCertSign, KeyUsagePurpose::CrlSign];
    let ca_cert = ca.self_signed(&ca_key).unwrap();
    let key = KeyPair::generate().unwrap();
    let leaf = CertificateParams::new(vec!["127.0.0.1".to_string()]).unwrap();
    let leaf = leaf.signed_by(&key, &Issuer::from_params(&ca, &ca_key)).unwrap();
    let config = ServerConfig::builder_with_provider(Arc::new(rustls::crypto::ring::default_provider()))
        .with_safe_default_protocol_versions()
        .unwrap()
        .with_no_client_auth()
        .with_single_cert(vec![leaf.der().clone()], PrivatePkcs8KeyDer::from(key.serialize_der()).into())
        .unwrap();
    (ca_cert.pem(), Arc::new(config))
}

fn serve(tcp: TcpStream, config: Arc<ServerConfig>, ending: Ending, sent: &Sent) {
    let mut tls = StreamOwned::new(ServerConnection::new(config).unwrap(), tcp);
    let Some(head) = read_head(&mut tls) else { return };
    if !head.starts_with("POST") {
        let body = r#"{"data":[{"id":"stub"}]}"#;
        let _ = write!(tls, "HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: {}\r\n\r\n{body}", body.len());
        return;
    }
    // 沒有 content-length：內容以連線關閉為結尾，少了 `close_notify` 就是讀取錯誤。
    let _ = write!(tls, "HTTP/1.1 200 OK\r\ncontent-type: text/event-stream\r\nconnection: close\r\n\r\n{EVENTS}");
    if matches!(ending, Ending::CloseAfterStop | Ending::HoldAfterStop | Ending::CloseAfterStopReason) {
        let _ = write!(tls, "{STOP_REASON}");
    }
    if matches!(ending, Ending::CloseAfterStop | Ending::HoldAfterStop) {
        let _ = write!(tls, "data: {{\"type\":\"message_stop\"}}\n\n");
    }
    let _ = tls.flush();
    sent.lock().unwrap().push(Instant::now());
    if matches!(ending, Ending::HoldAfterStop) {
        std::thread::sleep(Duration::from_secs(10));
    }
    // 丟棄 `StreamOwned` 只關閉 TCP，不送 `close_notify`。
}

fn start(ending: Ending) -> (Sandbox, Sent) {
    let (ca, config) = certificates();
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let endpoint = format!("https://127.0.0.1:{}", listener.local_addr().unwrap().port());
    let sent = Sent::default();
    let log = Arc::clone(&sent);
    std::thread::spawn(move || {
        for tcp in listener.incoming().flatten() {
            let (config, log) = (Arc::clone(&config), Arc::clone(&log));
            std::thread::spawn(move || serve(tcp, config, ending, &log));
        }
    });
    let sandbox = Sandbox::new(&endpoint);
    let ca = sandbox.write("ca.pem", ca);
    (sandbox.with("SSL_CERT_FILE", ca.to_str().unwrap()), sent)
}

#[test]
fn print_succeeds_when_tcp_closes_after_message_stop() {
    let (sandbox, sent) = start(Ending::CloseAfterStop);
    let out = sandbox.run(&["-p", "go"]);
    assert_eq!(out.code, Some(0), "{}", out.stderr);
    assert!(out.stdout.contains("hello-over-tls"), "{}", out.stdout);
    assert_eq!(sent.lock().unwrap().len(), 1);
}

#[test]
fn interactive_shows_the_reply_when_tcp_closes_after_message_stop() {
    let (sandbox, sent) = start(Ending::CloseAfterStop);
    let mut session = Session::start(&sandbox);
    session.wait_prompt();
    session.send("go", "hello-over-tls");
    session.send("/usage", "Plan usage");
    assert!(!session.screen().contains("close_notify"), "{}", session.screen());
    assert_eq!(sent.lock().unwrap().len(), 1);
}

#[test]
fn print_does_not_wait_for_an_open_connection() {
    let (sandbox, sent) = start(Ending::HoldAfterStop);
    let out = sandbox.run(&["-p", "go"]);
    assert_eq!(out.code, Some(0), "{}", out.stderr);
    assert!(out.stdout.contains("hello-over-tls"), "{}", out.stdout);
    let sent = sent.lock().unwrap();
    assert_eq!(sent.len(), 1);
    assert!(sent[0].elapsed() < Duration::from_secs(2), "{:?}", sent[0].elapsed());
}

#[test]
fn closing_before_message_stop_is_still_an_error() {
    // 沒有 stop_reason、沒有 message_stop：FR-168-28 自動接續 3 次後仍失敗（共 4 個請求）。
    let (sandbox, sent) = start(Ending::CloseBeforeStop);
    let out = sandbox.run(&["-p", "go"]);
    assert_eq!(out.code, Some(1), "{}", out.stderr);
    assert!(out.stdout.contains("hello-over-tls") || out.stderr.contains("Connection lost mid-response."), "{}{}", out.stdout, out.stderr);
    let n = sent.lock().unwrap().len();
    assert_eq!(n, 4, "模型請求數");
}

/// AC-168-40：收到帶 `stop_reason` 的 `message_delta` 後斷線 → 回合正常結束，無重送、無通知。
#[test]
fn closing_after_stop_reason_completes_the_turn() {
    let (sandbox, sent) = start(Ending::CloseAfterStopReason);
    let out = sandbox.run(&["-p", "go"]);
    assert_eq!(out.code, Some(0), "{}", out.stderr);
    assert!(out.stdout.contains("hello-over-tls"), "{}", out.stdout);
    assert_eq!(sent.lock().unwrap().len(), 1);
}
