//! D-244（REQ-327 FR-327-14）：收到 `message_stop` 就完成，不等連線關閉。
//!
//! 這裡驗證封包的切法與最後一行沒有換行；真正的 TLS 連線見 CLI 的 `d244_tls_message_stop`。
//! `content-length` 大於實際內容，因此 stub 斷線時 client 一定得到讀取錯誤。

use oh_my_moda_model::traits::{Generation, Model};
use oh_my_moda_model::{AnthropicModel, ClientTimeouts, RetryPolicy};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

const EVENTS: &str = r#"data: {"type":"message_start","message":{"usage":{"input_tokens":7,"output_tokens":1}}}

data: {"type":"content_block_delta","index":0,"delta":{"type":"text_delta","text":"hello message_stop"}}

data: {"type":"message_delta","delta":{"stop_reason":"end_turn"},"usage":{"output_tokens":5}}

"#;

/// 同上但不含 `stop_reason`：斷線時應視為錯誤（FR-168-18）。
const EVENTS_NO_STOP_REASON: &str = r#"data: {"type":"message_start","message":{"usage":{"input_tokens":7,"output_tokens":1}}}

data: {"type":"content_block_delta","index":0,"delta":{"type":"text_delta","text":"hello message_stop"}}
"#;

const STOP: &str = r#"data: {"type":"message_stop"}"#;
const HOLD: Duration = Duration::from_secs(10);

/// 讀完一個請求，避免關閉時還有未讀的資料。
fn read_request(stream: &TcpStream) {
    let mut reader = BufReader::new(stream);
    let mut length = 0;
    for line in reader.by_ref().lines().map_while(Result::ok) {
        if line.is_empty() {
            break;
        }
        if let Some(value) = line.to_ascii_lowercase().strip_prefix("content-length:") {
            length = value.trim().parse().unwrap();
        }
    }
    reader.read_exact(&mut vec![0; length]).unwrap();
}

struct Outcome {
    result: anyhow::Result<Generation>,
    events: Vec<String>,
    requests: usize,
    elapsed: Duration,
}

/// 每個 `parts` 為一個封包；全部送完後等 `hold` 才斷線。
async fn generate(parts: Vec<String>, hold: Duration) -> Outcome {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = format!("http://{}", listener.local_addr().unwrap());
    let requests = Arc::new(AtomicUsize::new(0));
    let counter = requests.clone();
    std::thread::spawn(move || {
        for mut stream in listener.incoming().flatten() {
            counter.fetch_add(1, Ordering::SeqCst);
            stream.set_nodelay(true).unwrap();
            read_request(&stream);
            let head = "HTTP/1.1 200 OK\r\ncontent-type: text/event-stream\r\ncontent-length: 100000\r\n\r\n";
            let _ = stream.write_all(head.as_bytes());
            for part in &parts {
                let _ = stream.write_all(part.as_bytes());
                std::thread::sleep(Duration::from_millis(30));
            }
            std::thread::sleep(hold);
        }
    });
    let timeouts = ClientTimeouts { connect: Duration::from_secs(2), read: Duration::from_secs(20), ..Default::default() };
    let model = AnthropicModel::with_timeouts(address, Some("test-key".into()), "test-model".into(), timeouts)
        .with_default_max_tokens(32_000)
        .with_retry_policy(RetryPolicy { max_retries: 2, base_delay: Duration::ZERO, ..Default::default() });
    let mut events = Vec::new();
    let start = Instant::now();
    let result = model
        .generate_with_events("hi", None, &mut |event| events.push(event["type"].as_str().unwrap().to_string()))
        .await;
    Outcome { result, events, requests: requests.load(Ordering::SeqCst), elapsed: start.elapsed() }
}

/// `message_stop` 與前面的事件同一個封包、分開、切在一行中間，以及最後一行沒有換行。
fn layouts() -> Vec<(&'static str, Vec<String>)> {
    let (first, second) = STOP.split_at(18);
    vec![
        ("同一個封包", vec![format!("{EVENTS}{STOP}\n\n")]),
        ("分開的封包", vec![EVENTS.into(), format!("{STOP}\n\n")]),
        ("切在一行中間", vec![format!("{EVENTS}{first}"), format!("{second}\n\n")]),
        ("CRLF", vec![EVENTS.into(), format!("{STOP}\r\n\r\n")]),
        ("同一個封包、沒有換行", vec![format!("{EVENTS}{STOP}")]),
        ("切在一行中間、沒有換行", vec![format!("{EVENTS}{first}"), second.into()]),
    ]
}

#[tokio::test]
async fn completes_at_message_stop() {
    for hold in [Duration::ZERO, HOLD] {
        for (name, parts) in layouts() {
            let out = generate(parts, hold).await;
            let reply = out.result.unwrap_or_else(|e| panic!("{name}（{hold:?}）：{e}"));
            assert_eq!(reply.text, "hello message_stop", "{name}");
            assert_eq!(reply.usage.unwrap().output_tokens, 5, "{name}");
            assert_eq!(out.requests, 1, "{name}");
            assert_eq!(out.events.iter().filter(|t| *t == "message_stop").count(), 1, "{name}：{:?}", out.events);
            assert!(out.elapsed < Duration::from_secs(2), "{name}：{:?}", out.elapsed);
        }
    }
}

/// `message_stop` 之前中斷仍是錯誤；內容文字含有 `message_stop` 不算收到。
/// 沒有 `stop_reason` 時，斷線即錯誤（FR-168-18）。有 `stop_reason` 時則視為完整（AC-168-40）。
#[tokio::test]
async fn disconnect_before_message_stop_is_an_error() {
    // 無 stop_reason：斷線即錯誤。
    for parts in [vec![EVENTS_NO_STOP_REASON.to_string()], vec![format!("{EVENTS_NO_STOP_REASON}{}", &STOP[..20])]] {
        assert!(generate(parts, Duration::ZERO).await.result.is_err());
    }
}

/// AC-168-40：已收到 `stop_reason` 後斷線，回應視為完整，不報錯。
#[tokio::test]
async fn disconnect_after_stop_reason_is_ok() {
    for parts in [vec![EVENTS.to_string()], vec![format!("{EVENTS}{}", &STOP[..20])]] {
        let out = generate(parts, Duration::ZERO).await;
        assert!(out.result.is_ok(), "stop_reason ＋ 斷線應視為完整：{:?}", out.result.err());
    }
}
