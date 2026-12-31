//! D-049：非串流 `generate()` 改以串流請求累積結果，長生成不會在等回應標頭時逾時。
//!
//! stub 模擬真實後端：請求含 `"stream":true` 時立即回 SSE 標頭、事件以小於閒置讀取
//! 逾時的間隔持續送出；否則等整段生成完成（總時長 > 閒置逾時）才回 JSON。舊碼的
//! `generate()` 走非串流，等標頭期間即逾時（(a) 在舊碼 FAIL）。

use oh_my_moda_model::traits::Model;
use oh_my_moda_model::{AnthropicModel, ClientTimeouts, RetryPolicy};
use serde_json::{Value, json};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};

const READ_TIMEOUT: Duration = Duration::from_secs(1);
const GAP: Duration = Duration::from_millis(300);
const PARTS: usize = 6;

fn model(addr: std::net::SocketAddr) -> AnthropicModel {
    AnthropicModel::with_timeouts(
        format!("http://{}", addr),
        Some("test-key".to_string()),
        "test-model".to_string(),
        ClientTimeouts {
            connect: Duration::from_secs(1),
            read: READ_TIMEOUT,
            ..Default::default()
        },
    )
    .with_default_max_tokens(32_000) // D-060：固定預設，不抓模型清單（stub 只收一個請求）
    .with_retry_policy(RetryPolicy {
        max_retries: 0,
        base_delay: Duration::ZERO,
        ..Default::default()
    })
}

/// 讀完 HTTP 請求，回傳本體。
async fn read_request(sock: &mut TcpStream) -> String {
    let mut buf = Vec::new();
    let mut tmp = [0u8; 4096];
    loop {
        let n = sock.read(&mut tmp).await.unwrap();
        assert!(n > 0, "client closed before sending request");
        buf.extend_from_slice(&tmp[..n]);
        if let Some(end) = buf.windows(4).position(|w| w == b"\r\n\r\n") {
            let head = String::from_utf8_lossy(&buf[..end]).to_ascii_lowercase();
            let len = head
                .lines()
                .find_map(|l| l.strip_prefix("content-length:"))
                .map(|v| v.trim().parse::<usize>().unwrap())
                .unwrap_or(0);
            while buf.len() < end + 4 + len {
                let n = sock.read(&mut tmp).await.unwrap();
                assert!(n > 0);
                buf.extend_from_slice(&tmp[..n]);
            }
            return String::from_utf8_lossy(&buf[end + 4..]).into_owned();
        }
    }
}

fn event(e: &Value) -> String {
    format!("event: {}\ndata: {}\n\n", e["type"].as_str().unwrap(), e)
}

fn text_delta(t: &str) -> Value {
    json!({"type": "content_block_delta", "index": 0, "delta": {"type": "text_delta", "text": t}})
}

/// 串流事件序列：`parts` 段文字，`mid_error` 時在第 3 段後插入 error 事件。
fn events(mid_error: bool) -> Vec<Value> {
    let mut out = vec![
        json!({"type": "message_start", "message": {"usage": {"input_tokens": 3, "output_tokens": 1}}}),
        json!({"type": "content_block_start", "index": 0, "content_block": {"type": "text", "text": ""}}),
    ];
    for i in 0..PARTS {
        out.push(text_delta(&format!("part{} ", i)));
        if mid_error && i == 2 {
            out.push(json!({"type": "error", "error": {"type": "api_error", "message": "boom mid-stream"}}));
        }
    }
    out.push(json!({"type": "content_block_stop", "index": 0}));
    out.push(json!({"type": "message_delta", "delta": {"stop_reason": "end_turn"}, "usage": {"output_tokens": 9}}));
    out.push(json!({"type": "message_stop"}));
    out
}

/// 啟動 stub；回傳位址與收到的請求本體。`gap` 為串流事件間隔。
async fn spawn_backend(gap: Duration, mid_error: bool) -> (std::net::SocketAddr, Arc<Mutex<Vec<String>>>) {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let seen = Arc::new(Mutex::new(Vec::new()));
    let log = seen.clone();
    tokio::spawn(async move {
        let Ok((mut sock, _)) = listener.accept().await else { return };
        let body = read_request(&mut sock).await;
        let wants_stream = body.contains("\"stream\":true");
        log.lock().unwrap().push(body);
        let evs = events(mid_error);
        if wants_stream {
            let head = "HTTP/1.1 200 OK\r\ncontent-type: text/event-stream\r\nconnection: close\r\n\r\n";
            let _ = sock.write_all(head.as_bytes()).await;
            for e in &evs {
                tokio::time::sleep(gap).await;
                if sock.write_all(event(e).as_bytes()).await.is_err() {
                    return;
                }
                let _ = sock.flush().await;
            }
        } else {
            // 非串流：整段生成完成才回標頭（總時長 > 閒置逾時）。
            tokio::time::sleep(gap * evs.len() as u32).await;
            let text: String = (0..PARTS).map(|i| format!("part{} ", i)).collect();
            let payload = json!({"content": [{"type": "text", "text": text}],
                "stop_reason": "end_turn", "usage": {"input_tokens": 3, "output_tokens": 9}})
            .to_string();
            let resp = format!(
                "HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{}",
                payload.len(),
                payload
            );
            let _ = sock.write_all(resp.as_bytes()).await;
        }
        let _ = sock.flush().await;
    });
    (addr, seen)
}

#[tokio::test]
async fn a_generate_streams_long_generation_past_read_timeout() {
    let (addr, seen) = spawn_backend(GAP, false).await;
    let started = Instant::now();
    let generation = model(addr).generate("hi", None).await.expect("generate");
    assert!(
        started.elapsed() > READ_TIMEOUT * 2,
        "total must exceed the idle timeout, took {:?}",
        started.elapsed()
    );
    let expected: String = (0..PARTS).map(|i| format!("part{} ", i)).collect();
    assert_eq!(generation.text, expected);
    let bodies = seen.lock().unwrap();
    assert!(bodies[0].contains("\"stream\":true"), "request: {}", bodies[0]);
}

#[tokio::test]
async fn b_mid_stream_error_event_is_err() {
    let (addr, _) = spawn_backend(Duration::from_millis(20), true).await;
    let err = model(addr)
        .generate("hi", None)
        .await
        .expect_err("error event must fail")
        .to_string();
    assert!(err.contains("api_error"), "error: {}", err);
    assert!(err.contains("boom mid-stream"), "error: {}", err);
}

#[tokio::test]
async fn c_event_gap_longer_than_read_timeout_still_times_out() {
    let (addr, _) = spawn_backend(READ_TIMEOUT * 2, false).await;
    let started = Instant::now();
    let result = tokio::time::timeout(Duration::from_secs(10), model(addr).generate("hi", None))
        .await
        .expect("must not hang");
    let err = result.expect_err("idle gap must time out").to_string();
    assert!(err.contains("read timeout"), "error: {}", err);
    assert!(started.elapsed() < Duration::from_secs(8));
}
