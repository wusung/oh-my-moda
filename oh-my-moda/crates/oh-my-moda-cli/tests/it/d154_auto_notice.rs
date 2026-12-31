//! D-154：auto 模式的說明依「套用旗標之後」的權限模式決定，互動模式與 `-p` 相同。
//!
//! 說明印到 stderr；互動模式以 PTY 的原始輸出計算次數。每個「不印」的案例都先確認
//! 輸入列或回覆已經出現。
#![cfg(target_os = "linux")]

use crate::d214_support::Term;
use crate::d217_support::Sandbox;
use serde_json::json;
use std::io::{Read, Write};
use std::net::TcpListener;
use std::process::Stdio;
use std::time::Duration;

const NOTICE: &str = "ommd: note: auto permission mode";
const BYPASS: &[&str] = &["--permission-mode", "bypassPermissions"];
const FILE: &[&str] = &["--file", "file_abc:./d154-file.txt"];

/// 檔案下載端點；其他路徑一律 404。
fn file_server() -> u16 {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    std::thread::spawn(move || {
        for mut stream in listener.incoming().flatten() {
            let _ = stream.set_read_timeout(Some(Duration::from_secs(10)));
            let (mut head, mut byte) = (Vec::new(), [0u8; 1]);
            while !head.ends_with(b"\r\n\r\n") && matches!(stream.read(&mut byte), Ok(1)) {
                head.push(byte[0]);
            }
            let head = String::from_utf8_lossy(&head);
            let path = head.split(' ').nth(1).unwrap_or("");
            let (status, body) = match path.ends_with("/files/file_abc/content") {
                true => ("200 OK", "stub-file-content"),
                false => ("404 Not Found", "{}"),
            };
            let len = body.len();
            let _ = write!(stream, "HTTP/1.1 {status}\r\ncontent-length: {len}\r\nconnection: close\r\n\r\n{body}");
        }
    });
    port
}

fn sandbox(default_mode: &str) -> Sandbox {
    let sb = Sandbox::new();
    sb.settings(json!({"permissions": {"defaultMode": default_mode}}));
    sb
}

/// 啟動互動模式，等輸入列出現後回傳說明的次數。
fn interactive(default_mode: &str, args: &[&str]) -> usize {
    let sb = sandbox(default_mode);
    let term = Term::start(&sb, file_server(), (100, 40), args);
    if args.contains(&"--file") {
        let saved = std::fs::read_to_string(sb.path("proj/d154-file.txt")).unwrap();
        assert_eq!(saved, "stub-file-content");
    }
    String::from_utf8_lossy(&term.raw()).matches(NOTICE).count()
}

/// 以 `-p` 執行，確認有回覆後回傳說明的次數。
fn print(default_mode: &str, args: &[&str]) -> usize {
    let sb = sandbox(default_mode);
    let (_stub, port) = crate::d217_support::stub::Stub::start(vec![]);
    let args = [&["-p", "hi"], args].concat();
    let out = sb.command(port, &args).stdin(Stdio::null()).output().unwrap();
    let stderr = String::from_utf8_lossy(&out.stderr).into_owned();
    assert!(out.status.success(), "{stderr}");
    assert!(String::from_utf8_lossy(&out.stdout).contains("END"), "沒有回覆：{stderr}");
    stderr.matches(NOTICE).count()
}

#[test]
fn d154_interactive_flag_replaces_configured_auto() {
    assert_eq!(interactive("auto", &[]), 1);
    assert_eq!(interactive("auto", BYPASS), 0);
}

#[test]
fn d154_interactive_auto_flag_prints_once() {
    assert_eq!(interactive("default", &["--permission-mode", "auto"]), 1);
    assert_eq!(interactive("default", BYPASS), 0);
    assert_eq!(interactive("bypassPermissions", &["--permission-mode", "default"]), 0);
}

/// `--file` 會先載入一次設定；印的條件與不加 `--file` 相同。
#[test]
fn d154_interactive_with_file_follows_the_flag() {
    assert_eq!(interactive("auto", FILE), 1);
    assert_eq!(interactive("auto", &[FILE, BYPASS].concat()), 0);
}

#[test]
fn d154_print_flag_replaces_configured_auto() {
    assert_eq!(print("auto", &[]), 1);
    assert_eq!(print("auto", BYPASS), 0);
}
