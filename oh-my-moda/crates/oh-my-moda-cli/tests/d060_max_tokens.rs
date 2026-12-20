//! D-060：`ommd` 送出的 `max_tokens`。每個案例獨立子程序，環境變數不互相干擾。
//! (a) 未設任何變數 → 32000；(d) `--max-tokens 55` 優先於 `OMMD_MAX_TOKENS` 與
//! `CLAUDE_CODE_MAX_OUTPUT_TOKENS`；(b) 只設 `CLAUDE_CODE_MAX_OUTPUT_TOKENS` → 採用；
//! (e) 模型清單上限 8192、不帶 --model → 8192；(f) critique＋CC 變數 → 16384。網路只到 127.0.0.1 stub。

use serde_json::Value;
use std::io::{Read, Write};
use std::net::TcpListener;
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::time::Duration;

const BIN: &str = env!("CARGO_BIN_EXE_ommd");
const REPLY: &str = r#"{"id":"m","type":"message","role":"assistant","model":"x","content":[{"type":"text","text":"ok"}],"stop_reason":"end_turn","usage":{"input_tokens":1,"output_tokens":1}}"#;

/// D-060 Redo：模型清單 `moda` 輸出上限 8192（context 16000）。
const LIST_CAP: &str = r#"{"data":[{"id":"moda","max_output_tokens":8192,"context_window":16000}],"has_more":false}"#;

/// 回傳 (port, 第一個請求 body 的接收端)；GET（模型清單）回 REPLY（沒有 data＝清單沒有上限）。
fn stub() -> (u16, mpsc::Receiver<Value>) {
    stub_with(REPLY)
}

/// 同 [`stub`]，但 GET 回 `models`。
fn stub_with(models: &'static str) -> (u16, mpsc::Receiver<Value>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        for stream in listener.incoming().take(6) {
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
            let reply = if buf.starts_with(b"GET") { models } else { REPLY };
            let resp = format!(
                "HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{}",
                reply.len(),
                reply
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
    let args: Vec<&str> = extra.iter().copied().chain(["--print", "hi"]).collect();
    sent(stub(), None, env, &args)
}

/// 以 `args` 執行 ommd，回傳第一個 POST 的 `max_tokens`；`settings` 寫入假 HOME 的 `~/.ommd/settings.json`。
fn sent(
    (port, rx): (u16, mpsc::Receiver<Value>),
    settings: Option<&str>,
    env: &[(&str, &str)],
    args: &[&str],
) -> Value {
    let home = tempfile::tempdir().unwrap();
    if let Some(json) = settings {
        std::fs::create_dir_all(home.path().join(".ommd")).unwrap();
        std::fs::write(home.path().join(".ommd/settings.json"), json).unwrap();
    }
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
        .args(args)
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

#[test]
fn e_cli_1b_list_output_limit_without_model_flag() {
    let args = ["--print", "hi"];
    assert_eq!(sent(stub_with(LIST_CAP), None, &[], &args), 8192);
}

#[test]
fn f_cli_5c_critique_ignores_claude_code_max_output_tokens() {
    let rules = r#"{"autoMode":{"allow":[{"label":"d060:test","tool":"bash","pattern":"echo *"}]}}"#;
    let env = [("CLAUDE_CODE_MAX_OUTPUT_TOKENS", "1234")];
    let args = ["auto-mode", "critique"];
    assert_eq!(sent(stub_with(LIST_CAP), Some(rules), &env, &args), 16384);
}
