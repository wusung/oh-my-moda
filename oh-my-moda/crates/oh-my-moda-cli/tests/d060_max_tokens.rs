//! D-060：`ommd --print` 送出的 `max_tokens`。每個案例獨立子程序，環境變數不互相干擾。
//! (a) 未設任何變數 → 32000；(d) `--max-tokens 55` 優先於 `OMMD_MAX_TOKENS` 與
//! `CLAUDE_CODE_MAX_OUTPUT_TOKENS`；(b) 只設 `CLAUDE_CODE_MAX_OUTPUT_TOKENS` → 採用。
//! 網路只到 127.0.0.1 stub。

use serde_json::Value;
use std::io::{Read, Write};
use std::net::TcpListener;
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::time::Duration;

const BIN: &str = env!("CARGO_BIN_EXE_ommd");
const REPLY: &str = r#"{"id":"m","type":"message","role":"assistant","model":"x","content":[{"type":"text","text":"ok"}],"stop_reason":"end_turn","usage":{"input_tokens":1,"output_tokens":1}}"#;

/// 回傳 (port, 第一個請求 body 的接收端)。
fn stub() -> (u16, mpsc::Receiver<Value>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        for stream in listener.incoming().take(4) {
            let Ok(mut s) = stream else { break };
            let mut buf = Vec::new();
            let mut tmp = [0u8; 8192];
            let body = loop {
                let n = s.read(&mut tmp).unwrap_or(0);
                if n == 0 {
                    break None;
                }
                buf.extend_from_slice(&tmp[..n]);
                let Some(end) = buf.windows(4).position(|w| w == b"\r\n\r\n") else {
                    continue;
                };
                let head = String::from_utf8_lossy(&buf[..end]).to_ascii_lowercase();
                let len = head
                    .lines()
                    .find_map(|l| l.strip_prefix("content-length:"))
                    .and_then(|v| v.trim().parse::<usize>().ok())
                    .unwrap_or(0);
                if buf.len() >= end + 4 + len {
                    break Some(buf[end + 4..end + 4 + len].to_vec());
                }
            };
            let resp = format!(
                "HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{}",
                REPLY.len(),
                REPLY
            );
            let _ = s.write_all(resp.as_bytes());
            if let Some(b) = body.and_then(|b| serde_json::from_slice(&b).ok()) {
                let _ = tx.send(b);
            }
        }
    });
    (port, rx)
}

fn sent_max_tokens(env: &[(&str, &str)], extra: &[&str]) -> Value {
    let (port, rx) = stub();
    let home = tempfile::tempdir().unwrap();
    let sessions = tempfile::tempdir().unwrap();
    let key = format!("test-{}-{port}", std::process::id());
    let mut cmd = Command::new(BIN);
    cmd.env("HOME", home.path())
        .env("OMMD_SESSIONS_DIR", sessions.path())
        .env("OMMD_BASE_URL", format!("http://127.0.0.1:{port}"))
        .env("OMMD_AUTH_TOKEN", key)
        .env("OMMD_MODEL", "moda") // D-064：未設模型不送請求
        .env_remove("OMMD_API_KEY")
        .env_remove("OMMD_SETTINGS_FILE")
        .env_remove("OMMD_MAX_TOKENS")
        .env_remove("CLAUDE_CODE_MAX_OUTPUT_TOKENS")
        .envs(env.iter().copied())
        .args(extra)
        .args(["--print", "hi"])
        .stdin(Stdio::null());
    let out = cmd.output().expect("spawn ommd");
    assert!(
        out.status.success(),
        "ommd failed: {:?}; stderr: {}",
        out.status,
        String::from_utf8_lossy(&out.stderr)
    );
    let body = rx
        .recv_timeout(Duration::from_secs(5))
        .expect("stub received no request");
    body["max_tokens"].clone()
}

#[test]
fn a_cli_default_is_32000() {
    assert_eq!(sent_max_tokens(&[], &[]), 32000);
}

#[test]
fn b_cli_claude_code_max_output_tokens() {
    assert_eq!(
        sent_max_tokens(&[("CLAUDE_CODE_MAX_OUTPUT_TOKENS", "12345")], &[]),
        12345
    );
}

#[test]
fn d_cli_flag_wins_over_both_env_vars() {
    let env = [
        ("OMMD_MAX_TOKENS", "777"),
        ("CLAUDE_CODE_MAX_OUTPUT_TOKENS", "12345"),
    ];
    assert_eq!(sent_max_tokens(&env, &["--max-tokens", "55"]), 55);
}
