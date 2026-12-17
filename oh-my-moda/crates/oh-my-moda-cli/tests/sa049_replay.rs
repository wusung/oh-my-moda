//! SA-049 Redo：`--replay-user-messages` 將 stdin 使用者訊息重新發送到 stdout（REQ-049）。
//! 驗收條件：AC-049-01 有旗標時輸出包含原始輸入與處理結果；
//! AC-049-02 無旗標時輸出不包含原始輸入；AC-049-03 大量輸入完整重播，不遺失、不 truncate。
//! 所有模型流量走本地模擬端點，不碰真端點、真憑證或真 HOME。

use std::io::{Read, Write};
use std::net::TcpListener;
use std::process::{Command, Stdio};
use std::thread;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

const BIN: &str = env!("CARGO_BIN_EXE_ommd");

fn isolated_dir(tag: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "ommd-sa049-{}-{}-{}",
        tag,
        std::process::id(),
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0)
    ));
    std::fs::create_dir_all(&dir).expect("create isolated dir");
    dir
}

/// 本地模擬 Anthropic Messages API：回應 200 JSON，內文 echo 最後一則使用者訊息。
fn start_echo_mock() -> u16 {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind mock server");
    let port = listener.local_addr().expect("local addr").port();
    thread::spawn(move || {
        for stream in listener.incoming().take(16) {
            let Ok(mut stream) = stream else { break };
            let _ = stream.set_read_timeout(Some(Duration::from_secs(8)));
            let mut buf = Vec::with_capacity(4096);
            let mut tmp = [0u8; 4096];
            let mut content_length: Option<usize> = None;
            let mut header_end: Option<usize> = None;
            loop {
                match stream.read(&mut tmp) {
                    Ok(0) => break,
                    Ok(n) => {
                        buf.extend_from_slice(&tmp[..n]);
                        if header_end.is_none() {
                            if let Some(pos) = buf.windows(4).position(|w| w == b"\r\n\r\n") {
                                header_end = Some(pos);
                                let headers = String::from_utf8_lossy(&buf[..pos]);
                                for line in headers.lines() {
                                    let lower = line.to_ascii_lowercase();
                                    if let Some(rest) = lower.strip_prefix("content-length:") {
                                        content_length = rest.trim().parse().ok();
                                    }
                                }
                                if content_length.is_none() {
                                    content_length = Some(0);
                                }
                            }
                        }
                        if let (Some(pos), Some(cl)) = (header_end, content_length) {
                            if buf.len() >= pos + 4 + cl {
                                break;
                            }
                        }
                    }
                    Err(_) => break,
                }
            }
            let body_start = header_end.map(|p| p + 4).unwrap_or(buf.len());
            let echo = extract_last_user_text(&buf[body_start..]);
            let payload = format_payload(&echo);
            let resp = format!(
                "HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{}",
                payload.len(),
                payload
            );
            let _ = stream.write_all(resp.as_bytes());
            let _ = stream.flush();
        }
    });
    port
}

/// 從訊息本文擷取最後一則使用者訊息文字；失敗則原樣回傳（測試只需非空回答）。
fn extract_last_user_text(body: &[u8]) -> String {
    let text = String::from_utf8_lossy(body).trim().to_string();
    serde_json::from_str::<serde_json::Value>(&text)
        .ok()
        .and_then(|v| {
            v["messages"]
                .as_array()
                .and_then(|ms| ms.iter().rev().find(|m| m["role"] == "user"))
                .and_then(|m| match &m["content"] {
                    serde_json::Value::String(s) => Some(s.clone()),
                    serde_json::Value::Array(blocks) => {
                        let joined: String = blocks
                            .iter()
                            .filter(|b| b["type"] == "text")
                            .filter_map(|b| b["text"].as_str())
                            .collect();
                        (!joined.is_empty()).then_some(joined)
                    }
                    _ => None,
                })
        })
        .unwrap_or(text)
}

/// 組裝模擬回應 JSON（文字 braces 手動脫離，避免 raw string 分隔符與 format! 衝突）。
fn format_payload(echo: &str) -> String {
    let mut s = String::new();
    s.push_str("{\"id\":\"msg_mock\",\"type\":\"message\",\"role\":\"assistant\",\"model\":\"mock\",");
    s.push_str("\"content\":[{\"type\":\"text\",\"text\":\"");
    s.push_str(echo);
    s.push_str("\"}],\"stop_reason\":\"end_turn\",\"usage\":{\"input_tokens\":1,\"output_tokens\":1}}");
    s
}

fn ommd_cmd(port: u16) -> Command {
    let mut cmd = Command::new(BIN);
    cmd.env("HOME", isolated_dir("home"))
        .env("OMMD_BASE_URL", format!("http://127.0.0.1:{port}"))
        .env("OMMD_AUTH_TOKEN", "test-fake-token")
        .env_remove("OMMD_API_KEY")
        .env_remove("OMMD_SETTINGS_FILE")
        .env_remove("OMMD_NONINTERACTIVE")
        .env_remove("ANTHROPIC_BASE_URL")
        .env_remove("ANTHROPIC_AUTH_TOKEN")
        .env_remove("ANTHROPIC_API_KEY")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    cmd
}

/// 執行 omod，將 input 寫入 stdin 後關閉，回傳輸出。
fn run(port: u16, args: &[&str], input: &str) -> std::process::Output {
    let mut cmd = ommd_cmd(port);
    cmd.args(args);
    let mut child = cmd.spawn().unwrap_or_else(|e| panic!("spawn omod: {e}"));
    let mut stdin = child.stdin.take().expect("stdin pipe");
    stdin.write_all(input.as_bytes()).expect("write stdin");
    drop(stdin);
    child.wait_with_output().expect("wait omod exit")
}

fn assert_success(out: &std::process::Output, case: &str) {
    assert!(
        out.status.success(),
        "{case}: 期望退出碼 0，stderr={}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn sa049_replay_with_flag_contains_input_and_answer() {
    // AC-049-01：有 --replay-user-messages 時，輸出包含原始 stdin 與處理結果。
    let port = start_echo_mock();
    let out = run(port, &["--replay-user-messages", "--print", "processing"], "test input\n");
    assert_success(&out, "AC-049-01");
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(
        stdout.contains("test input"),
        "AC-049-01: 重播的 stdin 遺失，stdout={stdout:?}"
    );
    assert!(
        stdout.contains("processing"),
        "AC-049-01: 處理結果遺失，stdout={stdout:?}"
    );
}

#[test]
fn sa049_no_replay_without_flag() {
    // AC-049-02：未指定旗標時，輸出不得包含原始 stdin。
    let port = start_echo_mock();
    let out = run(port, &["--print", "processing"], "test input\n");
    assert_success(&out, "AC-049-02");
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(
        !stdout.contains("test input"),
        "AC-049-02: 無旗標時 stdin 不得洩漏到輸出，stdout={stdout:?}"
    );
    assert!(
        stdout.contains("processing"),
        "AC-049-02: 處理結果遺失，stdout={stdout:?}"
    );
}

#[test]
fn sa049_replay_large_input_not_truncated() {
    // AC-049-03：大量輸入完整重播，不遺失、不 truncate、無斷管錯誤。
    let port = start_echo_mock();
    let input = "x".repeat(1000);
    let out = run(port, &["--replay-user-messages", "--print", "processing"], &input);
    assert_success(&out, "AC-049-03");
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(
        stdout.contains(&input),
        "AC-049-03: 大量輸入遺失或 truncate，stdout len={}",
        stdout.len()
    );
    assert_eq!(
        stdout.matches('x').count(),
        1000,
        "AC-049-03: x 的數量應為 1000，stdout={stdout:?}"
    );
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
        !stderr.contains("broken pipe") && !stderr.contains("Broken pipe"),
        "AC-049-03: 不得出現斷管錯誤，stderr={stderr:?}"
    );
}
