//! D-110（REQ-168 FR-168-29）：stream-json 的 `system/api_retry` 事件（anthropic 路徑）。
//!
//! 假端點依序回覆腳本，用完後一律成功；HOME 為 tempdir，只用假 token。
//! 每個測試自備 stub，避免執行期序耦合。
#![cfg(unix)]

use serde_json::Value;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::process::{Command, Output, Stdio};
use std::time::Duration;

#[derive(Clone, Copy)]
enum Act {
    Status(u16),
    /// 串流中的 `error` 事件。
    StreamError(&'static str),
    /// 讀完請求後直接斷線（連線重置）。
    Close,
    /// 不回應，保持連線（讀取逾時前未收到標頭）。
    Hang,
    /// 只送標頭，之後不再送資料（已收到標頭後的讀取逾時）。
    HeadersOnly,
}

fn start(script: &'static [Act]) -> u16 {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    std::thread::spawn(move || {
        let mut next = 0usize;
        for mut stream in listener.incoming().flatten() {
            let Some(is_post) = read_request(&mut stream) else { continue };
            if !is_post {
                respond(&mut stream, 404, "application/json", "{}");
                continue;
            }
            let act = script.get(next).copied();
            next += 1;
            match act {
                None => respond(
                    &mut stream,
                    200,
                    "application/json",
                    r#"{"content":[{"type":"text","text":"pong"}],"stop_reason":"end_turn","usage":{"input_tokens":1,"output_tokens":1}}"#,
                ),
                Some(Act::Status(status)) => {
                    respond(&mut stream, status, "application/json", r#"{"error":{"type":"x","message":"SECRET-BODY"}}"#)
                }
                Some(Act::StreamError(kind)) => {
                    let data = serde_json::json!({"type": "error", "error": {"type": kind, "message": "SECRET-BODY"}});
                    respond(&mut stream, 200, "text/event-stream", &format!("event: error\ndata: {data}\n\n"));
                }
                Some(Act::Close) => {}
                Some(Act::Hang) => {
                    // 保持連線不回應，讓 client 讀取逾時
                    let _ = stream.set_read_timeout(Some(Duration::from_secs(2)));
                    let _ = stream.read(&mut [0u8; 1]);
                }
                Some(Act::HeadersOnly) => {
                    let _ = stream.write_all(b"HTTP/1.1 200 X\r\ncontent-type: text/event-stream\r\ncontent-length: 99\r\n\r\n");
                    let _ = stream.set_read_timeout(Some(Duration::from_secs(2)));
                    let _ = stream.read(&mut [0u8; 1]);
                }
            }
        }
    });
    port
}

fn respond(stream: &mut TcpStream, status: u16, content_type: &str, body: &str) {
    let len = body.len();
    let _ = write!(
        stream,
        "HTTP/1.1 {status} X\r\ncontent-type: {content_type}\r\ncontent-length: {len}\r\nconnection: close\r\n\r\n{body}"
    );
}

/// 讀完一個請求，回是否為 POST。
fn read_request(stream: &mut TcpStream) -> Option<bool> {
    let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
    let (mut buf, mut tmp) = (Vec::new(), [0u8; 8192]);
    loop {
        let n = stream.read(&mut tmp).ok().filter(|&n| n > 0)?;
        buf.extend_from_slice(&tmp[..n]);
        let Some(end) = buf.windows(4).position(|w| w == b"\r\n\r\n") else { continue };
        let head = String::from_utf8_lossy(&buf[..end]).to_ascii_lowercase();
        let len = head.lines().find_map(|l| l.strip_prefix("content-length:")).map_or(0, |v| v.trim().parse().unwrap());
        if buf.len() >= end + 4 + len {
            return Some(head.starts_with("post"));
        }
    }
}

fn run(script: &'static [Act], format: &str, max_retries: &str) -> Output {
    let home = tempfile::tempdir().unwrap();
    let port = start(script);
    Command::new(env!("CARGO_BIN_EXE_ommd"))
        .current_dir(home.path())
        .env("HOME", home.path())
        .env("OMMD_SESSIONS_DIR", home.path().join("sessions"))
        .env("OMMD_MEMORY_DIR", home.path().join("memory"))
        .env("OMMD_INTERRUPT_DIR", home.path().join("interrupts"))
        .env("OMMD_BASE_URL", format!("http://127.0.0.1:{port}"))
        .env("OMMD_AUTH_TOKEN", "SECRET-KEY")
        .env("OMMD_MODEL", "main-model")
        .env("OMMD_TRUST_WORKSPACE", "1")
        .env("OMMD_MODEL_READ_TIMEOUT_SECS", "1")
        .env("CLAUDE_CODE_MAX_RETRIES", max_retries)
        .env("LC_ALL", "C.UTF-8")
        .env_remove("OMMD_API_KEY")
        .env_remove("MODA_API_KEY")
        .env_remove("OMMD_SETTINGS_FILE")
        .stdin(Stdio::null())
        .args(["-p", "SECRET-PROMPT", "--output-format", format])
        .output()
        .unwrap()
}

fn lines(out: &Output) -> Vec<Value> {
    String::from_utf8_lossy(&out.stdout)
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| serde_json::from_str(l).expect(l))
        .collect()
}

fn retries(lines: &[Value]) -> Vec<Value> {
    lines.iter().filter(|l| l["subtype"] == "api_retry").cloned().collect()
}

/// 只失敗一次時的事件。
fn single(script: &'static [Act]) -> Value {
    let out = run(script, "stream-json", "10");
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    let events = retries(&lines(&out));
    assert_eq!(events.len(), 1, "{events:?}");
    assert!(!events[0].to_string().contains("SECRET"), "{}", events[0]);
    events[0].clone()
}

/// AC-168-42：順序、欄位與值。
#[test]
fn ac42_event_order_and_fields() {
    let out = run(&[Act::Status(503)], "stream-json", "10");
    let lines = lines(&out);
    let kinds: Vec<_> = lines.iter().map(|l| (l["type"].as_str().unwrap(), l["subtype"].as_str().unwrap_or(""))).collect();
    assert_eq!(kinds, [("system", "init"), ("system", "api_retry"), ("assistant", ""), ("result", "success")]);
    let event = &lines[1];
    let mut keys: Vec<_> = event.as_object().unwrap().keys().map(String::as_str).collect();
    keys.sort_unstable();
    assert_eq!(
        keys,
        ["attempt", "error", "error_status", "max_retries", "retry_delay_ms", "session_id", "subtype", "type", "uuid"]
    );
    assert_eq!((&event["attempt"], &event["max_retries"]), (&1.into(), &10.into()));
    assert_eq!((&event["error_status"], &event["error"]), (&503.into(), &"server_error".into()));
    assert!((500..=625).contains(&event["retry_delay_ms"].as_u64().unwrap()), "{event}");
    assert_eq!(event["session_id"], lines[0]["session_id"]);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.contains("retrying in"), "stderr 提示照舊");
}

/// AC-168-43、47：分類與狀態碼；事件不含 prompt、金鑰、回應本文。
#[test]
fn ac43_error_mapping() {
    let cases: [(&'static [Act], &str, Value); 7] = [
        (&[Act::Status(429)], "rate_limit", 429.into()),
        (&[Act::Status(529)], "overloaded", 529.into()),
        (&[Act::StreamError("overloaded_error")], "overloaded", 529.into()),
        (&[Act::Status(502)], "server_error", 502.into()),
        (&[Act::StreamError("api_error")], "server_error", 500.into()),
        (&[Act::Status(408)], "unknown", 408.into()),
        (&[Act::Close], "unknown", Value::Null),
    ];
    for (script, error, status) in cases {
        let event = single(script);
        assert_eq!(event["error"], error, "{event}");
        assert_eq!(event.get("error_status"), Some(&status), "{event}");
        assert!(event.get("no_response").is_none(), "{event}");
        let event_str = event.to_string();
        assert!(!event_str.contains("SECRET-PROMPT"), "{event}");
        assert!(!event_str.contains("SECRET-KEY"), "{event}");
        assert!(!event_str.contains("SECRET-BODY"), "{event}");
    }
}

/// AC-168-44：只有未收到標頭的讀取逾時才有 `no_response`。
#[test]
fn ac44_no_response_only_before_headers() {
    let event = single(&[Act::Hang]);
    assert_eq!(event["max_retries"], 1);
    assert_eq!((&event["error"], event.get("error_status")), (&"unknown".into(), Some(&Value::Null)));
    assert_eq!(event["no_response"]["retry_wait_ms"], 1000);
    assert!(event["no_response"]["waited_ms"].as_u64().unwrap() >= 1000, "{event}");

    let event = single(&[Act::HeadersOnly]);
    assert_eq!(event["error"], "unknown");
    assert!(event.get("no_response").is_none(), "{event}");
}

/// AC-168-45：每次重試一個事件；不可重試的錯誤沒有事件。
#[test]
fn ac45_one_event_per_retry() {
    let events = lines(&run(&[Act::Status(503); 3], "stream-json", "2"));
    let retried = retries(&events);
    let attempts: Vec<_> = retried.iter().map(|e| e["attempt"].as_u64().unwrap()).collect();
    assert_eq!(attempts, [1, 2]);
    assert_ne!(retried[0]["uuid"], retried[1]["uuid"]);
    assert_eq!(events.last().unwrap()["is_error"], true);

    let events = lines(&run(&[Act::Status(400)], "stream-json", "2"));
    assert!(retries(&events).is_empty(), "{events:?}");
}

/// AC-168-46：text 與 json 的 stdout 沒有事件。
#[test]
fn ac46_other_formats_unchanged() {
    for format in ["text", "json"] {
        let out = run(&[Act::Status(503)], format, "10");
        let stdout = String::from_utf8_lossy(&out.stdout);
        assert!(stdout.contains("pong") && !stdout.contains("api_retry"), "{format}: {stdout}");
        let stderr = String::from_utf8_lossy(&out.stderr);
        assert!(stderr.contains("retrying in"), "{format}");
    }
}
