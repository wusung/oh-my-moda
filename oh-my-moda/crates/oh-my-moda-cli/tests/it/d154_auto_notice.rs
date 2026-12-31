//! D-154：互動模式開頭不應因設定檔 `defaultMode: auto` 而誤印 auto 權限說明；
//! `--permission-mode bypassPermissions` 時必須不印。實際權限模式以旗標為準，
//! 只有提示文字受影響（非安全問題）。
//!
//! 說明文字 `ommd: note: auto permission mode` 印到 stderr，以原始 PTY 輸出判定。
//! 互動模式以 `d214_support::Term`（PTY）執行，HOME 隔離，模型走本機 stub。
//! `--file` 走同一 `load_cli_settings` → `apply_mode_with_notice` 路徑；`-p` 以行程
//! 直接呼叫並擷取 stderr。
#![cfg(target_os = "linux")]

use crate::d214_support::Term;
use crate::d217_support::Sandbox;
use serde_json::json;
use std::env;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

const NEEDLE: &str = "ommd: note: auto permission mode";
const SIZE: (u16, u16) = (100, 40);

/// 本機 stub：GET /v1/models → 404；GET /v1/files/<id>/content → 200（供 --file）；
/// POST /v1/messages → end_turn 文字回覆。
fn start_stub() -> u16 {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    thread::spawn(move || {
        for stream in listener.incoming().take(64) {
            let Ok(mut stream) = stream else { break };
            let _ = stream.set_read_timeout(Some(Duration::from_secs(10)));
            let mut buf = Vec::new();
            let mut tmp = [0u8; 8192];
            loop {
                match stream.read(&mut tmp) {
                    Ok(0) | Err(_) => break,
                    Ok(n) => {
                        buf.extend_from_slice(&tmp[..n]);
                        if buf.windows(4).any(|w| w == b"\r\n\r\n") {
                            break;
                        }
                    }
                }
            }
            let head = String::from_utf8_lossy(&buf);
            let request_line = head.lines().next().unwrap_or("");
            let mut parts = request_line.split_whitespace();
            let method = parts.next().unwrap_or("");
            let path = parts.next().unwrap_or("");
            let (status, ctype, body): (&str, &str, String) = if path == "/v1/models" {
                ("404 Not Found", "application/json", "{}".to_string())
            } else if path.starts_with("/files/") && path.ends_with("/content") {
                ("200 OK", "application/octet-stream", "stub-file-content".to_string())
            } else if method == "POST" && path == "/v1/messages" {
                let json = serde_json::json!({
                    "id": "msg_stub",
                    "type": "message",
                    "role": "assistant",
                    "model": "stub",
                    "content": [{"type": "text", "text": "pong"}],
                    "stop_reason": "end_turn",
                    "usage": {"input_tokens": 1, "output_tokens": 1}
                });
                ("200 OK", "application/json", serde_json::to_string(&json).unwrap())
            } else {
                ("404 Not Found", "application/json", r#"{"error":"not found"}"#.to_string())
            };
            let resp = format!(
                "HTTP/1.1 {status}\r\ncontent-type: {ctype}\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{}",
                body.len(),
                body
            );
            let _ = stream.write_all(resp.as_bytes());
        }
    });
    port
}

/// 以互動模式啟動 ommd，等輸入列出現，回傳開頭說明出現次數。
fn interactive_notice_count(sb: &Sandbox, extra_args: &[&str]) -> usize {
    let port = start_stub();
    let mut term = Term::start(&sb, port, SIZE, extra_args);
    let raw = String::from_utf8_lossy(&term.raw()).into_owned();
    raw.matches(NEEDLE).count()
}

/// 以 `-p` 執行，回傳 stderr 中說明出現次數。
fn print_notice_count(settings_json: String, extra_args: &[&str]) -> usize {
    let home = tempfile::Builder::new()
        .prefix("ommd-d154-print-home-")
        .tempdir()
        .unwrap();
    let proj = tempfile::Builder::new()
        .prefix("ommd-d154-print-proj-")
        .tempdir()
        .unwrap();
    let proj_path = proj.path().canonicalize().unwrap();
    std::fs::create_dir_all(home.path().join(".ommd")).unwrap();
    std::fs::write(home.path().join(".ommd/settings.json"), settings_json).unwrap();
    let port = start_stub();
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_ommd"));
    cmd.current_dir(&proj_path)
        .env("HOME", home.path())
        .env("OMMD_BASE_URL", format!("http://127.0.0.1:{port}"))
        .env("OMMD_AUTH_TOKEN", "test-fake-token")
        .env("OMMD_MODEL", "stub")
        .env("OMMD_TRUST_WORKSPACE", "1")
        .arg("-p")
        .arg("hi")
        .args(extra_args)
        .stdout(Stdio::null())
        .stderr(Stdio::piped());
    let out = cmd.output().expect("spawn ommd");
    String::from_utf8_lossy(&out.stderr).matches(NEEDLE).count()
}

#[test]
fn d154_interactive_auto_default_prints_once() {
    // settings defaultMode = auto，無旗標 → 印 1 次
    let sb = Sandbox::new();
    sb.settings(json!({"permissions": {"defaultMode": "auto"}}));
    assert_eq!(interactive_notice_count(&sb, &[]), 1);
}

#[test]
fn d154_interactive_auto_bypass_permissions_prints_zero() {
    // settings defaultMode = auto，--permission-mode bypassPermissions → 不印
    let sb = Sandbox::new();
    sb.settings(json!({"permissions": {"defaultMode": "auto"}}));
    assert_eq!(
        interactive_notice_count(&sb, &["--permission-mode", "bypassPermissions"]),
        0
    );
}

#[test]
fn d154_interactive_bypass_permissions_default_prints_zero() {
    // settings defaultMode = bypassPermissions，無旗標 → 不印
    let sb = Sandbox::new();
    sb.settings(json!({"permissions": {"defaultMode": "bypassPermissions"}}));
    assert_eq!(interactive_notice_count(&sb, &[]), 0);
}

#[test]
fn d154_interactive_default_default_prints_zero() {
    // settings 未設 defaultMode（manual），無旗標 → 不印
    let sb = Sandbox::new();
    assert_eq!(interactive_notice_count(&sb, &[]), 0);
}

#[test]
fn d154_interactive_default_auto_flag_prints_once() {
    // settings manual，--permission-mode auto → 印 1 次
    let sb = Sandbox::new();
    assert_eq!(interactive_notice_count(&sb, &["--permission-mode", "auto"]), 1);
}

#[test]
fn d154_interactive_auto_default_with_file_prints_once() {
    // settings auto，無旗標，--file → 次數不變（1）
    let sb = Sandbox::new();
    sb.settings(json!({"permissions": {"defaultMode": "auto"}}));
    assert_eq!(
        interactive_notice_count(&sb, &["--file", "file_abc:./d154-file.txt"]),
        1
    );
}

#[test]
fn d154_interactive_auto_bypass_with_file_prints_zero() {
    // settings auto，--permission-mode bypassPermissions，--file → 次數不變（0）
    let sb = Sandbox::new();
    sb.settings(json!({"permissions": {"defaultMode": "auto"}}));
    assert_eq!(
        interactive_notice_count(
            &sb,
            &["--permission-mode", "bypassPermissions", "--file", "file_abc:./d154-file.txt"]
        ),
        0
    );
}

#[test]
fn d154_print_auto_default_prints_once() {
    // -p，settings auto，無旗標 → 1 次
    assert_eq!(
        print_notice_count(json!({"permissions": {"defaultMode": "auto"}}).to_string(), &[]),
        1
    );
}

#[test]
fn d154_print_auto_bypass_permissions_prints_zero() {
    // -p，settings auto，--permission-mode bypassPermissions → 0 次
    assert_eq!(
        print_notice_count(
            json!({"permissions": {"defaultMode": "auto"}}).to_string(),
            &["--permission-mode", "bypassPermissions"]
        ),
        0
    );
}
