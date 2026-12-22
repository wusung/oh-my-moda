//! D-049：`-p` 文字模式（無 `--output-format`）以串流請求累積結果，長生成總時長
//! 超過閒置讀取逾時（測試設 `OMMD_MODEL_READ_TIMEOUT_SECS=1`）仍成功輸出。
//!
//! stub 在 127.0.0.1：請求含 `"stream":true` 時立即回 SSE 標頭、每 300ms 送一個事件；
//! 否則等整段生成完成（約 3 秒）才回 JSON 標頭——舊碼的非串流路徑會在 1 秒後逾時。
//! 假 token、沙盒 HOME，不碰真實端點與憑證。

use std::io::{Read, Write};
use std::net::TcpListener;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};
use tempfile::TempDir;

const BIN: &str = env!("CARGO_BIN_EXE_ommd");
const GAP: Duration = Duration::from_millis(300);
const PARTS: usize = 6;

fn isolated_dir(tag: &str) -> TempDir {
    tempfile::Builder::new()
        .prefix(&format!("ommd-d049-{tag}-"))
        .tempdir()
        .expect("create isolated dir")
}

/// 讀完 HTTP 請求，回傳本體。
fn read_request(stream: &mut std::net::TcpStream) -> String {
    let mut buf = Vec::new();
    let mut tmp = [0u8; 8192];
    loop {
        let Ok(n) = stream.read(&mut tmp) else { break };
        if n == 0 {
            break;
        }
        buf.extend_from_slice(&tmp[..n]);
        if let Some(pos) = buf.windows(4).position(|w| w == b"\r\n\r\n") {
            let head = String::from_utf8_lossy(&buf[..pos]).to_lowercase();
            let len: usize = head
                .lines()
                .find_map(|l| l.strip_prefix("content-length:"))
                .and_then(|v| v.trim().parse().ok())
                .unwrap_or(0);
            if buf.len() >= pos + 4 + len {
                return String::from_utf8_lossy(&buf[pos + 4..]).into_owned();
            }
        }
    }
    String::new()
}

fn sse_events() -> Vec<String> {
    let mut evs = vec![
        r#"{"type":"message_start","message":{"usage":{"input_tokens":3,"output_tokens":1}}}"#.to_string(),
        r#"{"type":"content_block_start","index":0,"content_block":{"type":"text","text":""}}"#.to_string(),
    ];
    for i in 0..PARTS {
        evs.push(format!(
            r#"{{"type":"content_block_delta","index":0,"delta":{{"type":"text_delta","text":"part{i} "}}}}"#
        ));
    }
    evs.push(r#"{"type":"content_block_stop","index":0}"#.to_string());
    evs.push(r#"{"type":"message_delta","delta":{"stop_reason":"end_turn"},"usage":{"output_tokens":9}}"#.to_string());
    evs.push(r#"{"type":"message_stop"}"#.to_string());
    evs
}

fn start_slow_backend() -> u16 {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind mock server");
    let port = listener.local_addr().expect("local addr").port();
    std::thread::spawn(move || {
        for stream in listener.incoming().take(8) {
            let Ok(mut stream) = stream else { break };
            let _ = stream.set_read_timeout(Some(Duration::from_secs(10)));
            let body = read_request(&mut stream);
            if body.is_empty() {
                // D-060：ommd 先打 GET /v1/models 取模型上限；回 404（＝清單沒有上限），不佔腳本回覆（GET 無 body）
                let _ = stream.write_all(b"HTTP/1.1 404 Not Found\r\ncontent-type: application/json\r\ncontent-length: 2\r\nconnection: close\r\n\r\n{}");
                let _ = stream.flush();
                continue;
            }
            let evs = sse_events();
            if body.contains("\"stream\":true") {
                let head = "HTTP/1.1 200 OK\r\ncontent-type: text/event-stream\r\nconnection: close\r\n\r\n";
                let _ = stream.write_all(head.as_bytes());
                for e in &evs {
                    std::thread::sleep(GAP);
                    let ty = e.split('"').nth(3).unwrap_or("message");
                    if stream.write_all(format!("event: {ty}\ndata: {e}\n\n").as_bytes()).is_err() {
                        break;
                    }
                    let _ = stream.flush();
                }
            } else {
                std::thread::sleep(GAP * evs.len() as u32);
                let text: String = (0..PARTS).map(|i| format!("part{i} ")).collect();
                let payload = format!(
                    r#"{{"content":[{{"type":"text","text":"{text}"}}],"stop_reason":"end_turn","usage":{{"input_tokens":3,"output_tokens":9}}}}"#
                );
                let resp = format!(
                    "HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{}",
                    payload.len(),
                    payload
                );
                let _ = stream.write_all(resp.as_bytes());
            }
            let _ = stream.flush();
        }
    });
    port
}

#[test]
fn print_text_mode_long_generation_streams_past_read_timeout() {
    let port = start_slow_backend();
    let home = isolated_dir("home");
    let sessions = isolated_dir("sessions");
    let started = Instant::now();
    let output = Command::new(BIN)
        .env("HOME", home.path())
        .env("OMMD_SESSIONS_DIR", sessions.path())
        .env("OMMD_BASE_URL", format!("http://127.0.0.1:{port}"))
        .env("OMMD_AUTH_TOKEN", "test-fake-token")
        .env("OMMD_MODEL", "moda")
        .env("OMMD_MODEL_READ_TIMEOUT_SECS", "1")
        .env_remove("OMMD_API_KEY")
        .env_remove("OMMD_SETTINGS_FILE")
        .env_remove("ANTHROPIC_BASE_URL")
        .env_remove("ANTHROPIC_AUTH_TOKEN")
        .env_remove("ANTHROPIC_API_KEY")
        .args(["-p", "write a long answer"])
        .stdin(Stdio::null())
        .output()
        .expect("spawn ommd");
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        output.status.success(),
        "expected exit 0, got {:?}; stderr: {stderr}",
        output.status
    );
    assert!(started.elapsed() > Duration::from_secs(2), "took {:?}", started.elapsed());
    let expected: String = (0..PARTS).map(|i| format!("part{i} ")).collect();
    assert!(
        stdout.contains(expected.trim_end()),
        "stdout must carry the full streamed text, got: {stdout:?}; stderr: {stderr}"
    );
}
