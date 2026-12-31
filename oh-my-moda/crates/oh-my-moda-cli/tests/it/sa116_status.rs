//! SA-116（REQ-097）：互動模式 `/status` 的端到端測試。

#![cfg(target_os = "linux")]

use crate::d217_support::{stub::Stub, Sandbox, Tui, BAR};
use std::io::{BufRead, BufReader, Write};
use std::net::TcpListener;
use std::process::Stdio;
use std::sync::{Arc, Mutex};

const MODELS: &str = r#"{"data":[{"id":"stub"},{"id":"stub-two"}]}"#;

/// 只回答模型清單的端點；`reply` 為 false 時接受連線但不回應。回傳收到的請求行與連接埠。
fn endpoint(reply: bool) -> (Arc<Mutex<Vec<String>>>, u16) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let seen = Arc::new(Mutex::new(Vec::new()));
    let shared = seen.clone();
    std::thread::spawn(move || {
        let mut open = Vec::new();
        for mut stream in listener.incoming().flatten() {
            let mut lines = BufReader::new(stream.try_clone().unwrap()).lines().map_while(Result::ok);
            shared.lock().unwrap().push(lines.next().unwrap_or_default());
            lines.take_while(|l| !l.is_empty()).for_each(drop);
            if reply {
                let head = "HTTP/1.1 200 OK\r\ncontent-type: application/json\r\nconnection: close";
                let _ = write!(stream, "{head}\r\ncontent-length: {}\r\n\r\n{MODELS}", MODELS.len());
            } else {
                open.push(stream); // 保持連線
            }
        }
    });
    (seen, port)
}

fn no_chat(seen: &Mutex<Vec<String>>) {
    let seen = seen.lock().unwrap();
    assert!(!seen.is_empty() && seen.iter().all(|l| l.starts_with("GET ")), "{seen:?}");
}

/// 送出 `/status`，等第 `n` 次的連線結果，回傳畫面。
fn status(tui: &mut Tui, n: usize) -> String {
    tui.send("/status\r");
    tui.wait_count("Connection:    ", n);
    tui.wait("連線結果", || {
        let screen = tui.screen();
        screen.lines().filter_map(|l| l.split_once("Connection:")).filter(|(_, result)| !result.trim().is_empty()).count() >= n
    });
    tui.screen()
}

fn has_row(screen: &str, row: &str) -> bool {
    screen.lines().any(|l| l.trim() == row)
}

#[test]
fn shows_the_session_and_follows_the_model() {
    let (seen, port) = endpoint(true);
    let sb = Sandbox::new();
    let version = sb.command(port, &["--version"]).output().unwrap().stdout;
    let version = String::from_utf8(version).unwrap();
    let mut tui = Tui::start(&sb, port, BAR, &[]);
    let screen = status(&mut tui, 1);
    for row in ["Session kind:  interactive", "Model:         stub", "Provider:      moda (127.0.0.1)", "Connection:    OK"] {
        assert!(has_row(&screen, row), "{row}\n{screen}");
    }
    let shown = screen.lines().find_map(|l| l.trim().strip_prefix("Version:")).unwrap_or_default().trim().to_string();
    assert!(!shown.is_empty() && version.contains(&shown), "{shown:?} {version:?}");

    tui.send("/model stub-two\r");
    tui.wait("切換模型", || tui.screen().matches("stub-two").count() >= 2);
    let screen = status(&mut tui, 2);
    assert!(has_row(&screen, "Model:         stub-two"), "{screen}");
    no_chat(&seen);
}

#[test]
fn version_row_matches_the_version_flag() {
    let (_seen, port) = endpoint(true);
    let sb = Sandbox::new();
    let out = sb.command(port, &["--version"]).output().unwrap().stdout;
    let version = String::from_utf8(out).unwrap();
    let mut tui = Tui::start(&sb, port, BAR, &[]);
    let screen = status(&mut tui, 1);
    assert!(has_row(&screen, &format!("Version:       {}", version.trim())), "{version:?}\n{screen}");
}

/// 對照組（有設模型時顯示名稱）是 `shows_the_session_and_follows_the_model`。
#[test]
fn model_row_says_not_set_without_a_model() {
    let (_seen, port) = endpoint(true);
    let sb = Sandbox::new();
    let mut cmd = sb.command(port, &["--interactive"]);
    cmd.env_remove("OMMD_MODEL");
    let mut tui = Tui::spawn(cmd, BAR);
    tui.wait_count("❯ ", 1);
    let screen = status(&mut tui, 1);
    assert!(has_row(&screen, "Model:         not set"), "{screen}");
}

#[test]
fn an_unreachable_endpoint_is_reported() {
    let port = TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port();
    let sb = Sandbox::new();
    let mut tui = Tui::start(&sb, port, BAR, &[]);
    let screen = status(&mut tui, 1);
    assert!(screen.contains("Connection:    failed ("), "{screen}");
}

/// 端點不回應時最多等 5 秒，之後仍可輸入。
#[test]
fn a_silent_endpoint_times_out() {
    let (seen, port) = endpoint(false);
    let sb = Sandbox::new();
    let mut tui = Tui::start(&sb, port, BAR, &[]);
    let screen = status(&mut tui, 1);
    assert!(has_row(&screen, "Connection:    unknown (no response within 5s)"), "{screen}");
    let screen = status(&mut tui, 2);
    assert_eq!(screen.matches("no response within 5s").count(), 2, "{screen}");
    no_chat(&seen);
}

#[test]
fn secrets_are_not_shown() {
    let (_seen, port) = endpoint(true);
    let sb = Sandbox::new();
    let mut cmd = sb.command(port, &["--interactive"]);
    cmd.env("OMMD_BASE_URL", format!("http://someone:url-password-value@127.0.0.1:{port}/?q=query-value"));
    cmd.env("OMMD_AUTH_TOKEN", "fake-token-0123456789-abcdef");
    let mut tui = Tui::spawn(cmd, BAR);
    tui.wait_count("❯ ", 1);
    let screen = status(&mut tui, 1);
    assert!(screen.contains("Account:       env:"), "{screen}");
    let raw = tui.raw();
    for secret in ["url-password-value", "query-value", "fake-token-0123456789"] {
        assert!(!raw.contains(secret), "{secret}\n{screen}");
    }
}

/// 只比對整個指令名稱，`/statusline` 不受影響。
#[test]
fn statusline_is_a_different_command() {
    let (seen, port) = endpoint(true);
    let sb = Sandbox::new();
    let mut tui = Tui::start(&sb, port, BAR, &[]);
    tui.send("/statusline\r");
    let screen = status(&mut tui, 1);
    assert_eq!(screen.matches("Session kind:").count(), 1, "{screen}");
    no_chat(&seen);
}

/// 不是終端的互動模式（逐行輸出）也顯示會話名稱。
#[test]
fn line_output_mode_shows_the_session_name() {
    let (seen, port) = endpoint(true);
    let sb = Sandbox::new();
    let mut child = sb
        .command(port, &["--interactive", "--name", "line-name"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child.stdin.take().unwrap().write_all(b"/status\n/exit\n").unwrap();
    let out = child.wait_with_output().unwrap();
    assert!(out.status.success(), "{out:?}");
    let shown = String::from_utf8_lossy(&out.stdout);
    let named = shown.lines().filter_map(|l| l.split_once("Session name:")).any(|(_, name)| name.trim() == "line-name");
    assert!(named, "{shown}");
    no_chat(&seen);
}

#[test]
fn print_mode_does_not_support_it() {
    let (stub, port) = Stub::start(vec![]);
    let sb = Sandbox::new();
    let out = sb.command(port, &["-p", "/status"]).stdin(Stdio::null()).output().unwrap();
    assert!(out.status.success(), "{out:?}");
    assert_eq!(String::from_utf8_lossy(&out.stdout).trim(), "/status isn't available in this environment.");
    assert_eq!(stub.received(), 0);
}
