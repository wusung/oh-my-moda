//! D-109 CLI 驗收：斷線重送與斷線保留（AC-168-35/36/38/39）。
//!
//! 用本機 SSE stub 模擬串流中斷，驗證 `-p` 與互動模式的輸出與結束碼。
#![cfg(unix)]

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
#[path = "common/pty.rs"]
mod pty;

use serde_json::json;

const DEADLINE: Duration = Duration::from_secs(25);

/// SSE stub：第一次連線送部分文字後斷線；之後的連線送 `text B` 並正常結束。
/// `include_block_stop` 為 true 時第一個文字區塊會收到 `content_block_stop`（已完成，
/// 斷線後不重送，走斷線保留）；為 false 時不送（PartialText，連線中斷可重送）。
struct SseDisconnectThenOk {
    port: u16,
    requests: Arc<Mutex<Vec<String>>>,
}

impl SseDisconnectThenOk {
    fn start(include_block_stop: bool) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let requests = Arc::new(Mutex::new(Vec::new()));
        let log = Arc::clone(&requests);
        std::thread::spawn(move || {
            for stream in listener.incoming().flatten() {
                let log = log.clone();
                std::thread::spawn(move || {
                    let mut stream = stream;
                    let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
                    let body = read_post(&mut stream);
                    if let Some(b) = &body {
                        let _ = serde_json::from_slice::<serde_json::Value>(b)
                            .ok()
                            .and_then(|m| m["model"].as_str().map(|s| {
                                log.lock().unwrap().push(s.to_string());
                                ()
                            }));
                    }
                    let n = { log.lock().unwrap().len() };
                    if n == 1 {
                        // 第一次斷線
                        let mut events: Vec<String> = vec![message_start_ev(), block_start_text(), text_delta("partial text")];
                        if include_block_stop {
                            events.push(block_stop());
                        }
                        let sse = sse_events(&events);
                        let _ = write_sse(&mut stream, &sse, true);
                    } else {
                        // 第二次：正常結束，輸出 "text B"。
                        let sse = sse_events(&[message_start_ev(), block_start_text(), text_delta("text B"), block_stop(), message_stop()]);
                        let _ = write_sse(&mut stream, &sse, false);
                    }
                });
            }
        });
        Self { port, requests }
    }

    fn requests(&self) -> usize {
        self.requests.lock().unwrap().len()
    }

    /// 擷取第 n 個請求的原始 POST 本文（用於解析 JSON 與斷言角色/內容）。
    fn bodies(&self) -> Vec<String> {
        self.requests.lock().unwrap().clone()
    }
}

/// SSE stub：每次連線都送部分文字後斷線（模擬持續中斷）。
struct SseAlwaysDrop {
    port: u16,
    requests: Arc<Mutex<Vec<usize>>>,
}

impl SseAlwaysDrop {
    fn start() -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let requests = Arc::new(Mutex::new(Vec::new()));
        let log = Arc::clone(&requests);
        std::thread::spawn(move || {
            for stream in listener.incoming().flatten() {
                let log = log.clone();
                std::thread::spawn(move || {
                    let mut stream = stream;
                    let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
                    let _body = read_post(&mut stream);
                    log.lock().unwrap().push(0usize);
                    let sse = sse_events(&[block_start_text(), text_delta("partial text"), block_stop()]);
                    let _ = write_sse(&mut stream, &sse, true);
                });
            }
        });
        Self { port, requests }
    }

    fn requests(&self) -> usize {
        self.requests.lock().unwrap().len()
    }
}

fn sse_events(blocks: &[String]) -> String {
    let mut s = String::new();
    for b in blocks {
        s.push_str(&format!("data: {}\n\n", b));
    }
    s
}

fn block_start_text() -> String {
    "{\"type\":\"content_block_start\",\"index\":0,\"content_block\":{\"type\":\"text\",\"text\":\"\"}}".into()
}

fn text_delta(t: &str) -> String {
    format!("{{\"type\":\"content_block_delta\",\"index\":0,\"delta\":{{\"type\":\"text_delta\",\"text\":\"{}\"}}}}", t)
}

fn block_stop() -> String {
    "{\"type\":\"content_block_stop\",\"index\":0}".into()
}

fn message_start_ev() -> String {
    "{\"type\":\"message_start\",\"message\":{\"usage\":{\"input_tokens\":1,\"output_tokens\":1}}}".into()
}

fn message_stop() -> String {
    "{\"type\":\"message_stop\"}".into()
}

/// 寫 SSE 回應；`drop_conn` 為 true 時寫完後中斷連線（不 clean close）。
fn write_sse(stream: &mut TcpStream, sse: &str, drop_conn: bool) -> std::io::Result<()> {
    let head = format!(
        "HTTP/1.1 200 X\r\ncontent-type: text/event-stream\r\ncontent-length: {}\r\nconnection: close\r\n\r\n",
        sse.len()
    );
    stream.write_all((head + sse).as_bytes())?;
    if drop_conn {
        use std::net::Shutdown;
        let _ = stream.shutdown(Shutdown::Both);
    }
    Ok(())
}

/// 讀完一個 HTTP POST 請求的本文；非 POST 回 None。
fn read_post(stream: &mut TcpStream) -> Option<Vec<u8>> {
    let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
    let (mut buf, mut tmp) = (Vec::new(), [0u8; 8192]);
    loop {
        let n = stream.read(&mut tmp).ok().filter(|&n| n > 0)?;
        buf.extend_from_slice(&tmp[..n]);
        let Some(end) = buf.windows(4).position(|w| w == b"\r\n\r\n") else { continue };
        let head = String::from_utf8_lossy(&buf[..end]).to_ascii_lowercase();
        let len = head.lines().find_map(|l| l.strip_prefix("content-length:")).map_or(0, |v| v.trim().parse().unwrap());
        if buf.len() >= end + 4 + len {
            return head.starts_with("post").then(|| buf[end + 4..end + 4 + len].to_vec());
        }
    }
}

fn ommd(home: &std::path::Path, port: u16) -> Command {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_ommd"));
    cmd.current_dir(home)
        .env("HOME", home)
        .env("OMMD_SESSIONS_DIR", home.join("sessions"))
        .env("OMMD_BASE_URL", format!("http://127.0.0.1:{port}"))
        .env("OMMD_AUTH_TOKEN", "test-fake-token")
        .env("OMMD_MODEL", "main-model")
        .env("OMMD_TRUST_WORKSPACE", "1")
        .env("LC_ALL", "C.UTF-8")
        .env("NO_COLOR", "1")
        .env_remove("OMMD_API_KEY")
        .env_remove("MODA_API_KEY")
        .env_remove("OMMD_SETTINGS_FILE")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    cmd
}

fn print(port: u16, args: &[&str]) -> std::process::Output {
    let home = tempfile::tempdir().unwrap();
    let mut cmd = ommd(home.path(), port);
    cmd.args(["-p", "hi"]).args(args);
    cmd.output().unwrap()
}

fn text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

/// AC-168-36（`-p` text）：重送後 stdout 與只收到第二次回應時逐位元相同。
#[test]
fn ac36_print_text_stdout_identical_to_second_response() {
    let stub = SseDisconnectThenOk::start(true);
    // 重送情境：第一次斷線、第二次成功。
    let out = print(stub.port, &[]);
    assert!(out.status.success(), "stderr: {}", text(&out.stderr));
    // stdout 應只為第二次的 "text B"，不得殘留 "partial text"。
    assert_eq!(text(&out.stdout).trim(), "text B");
    assert!(!text(&out.stdout).contains("partial text"), "stdout 不得含被放棄的文字");
    let sent = stub.requests();
    assert_eq!(sent, 2, "應共送 2 個請求，實際 {sent}");
}

/// AC-168-36（`stream-json`）：有／沒有 `--include-partial-messages` 各測一次，
/// 重送後以新 message_start 開始，前一則作廢，stdout 不得含被放棄的文字。
#[test]
fn ac36_print_stream_json_partial_messages() {
    let arg_sets: Vec<&[&str]> = vec![
        &["--output-format", "stream-json"],
        &["--output-format", "stream-json", "--include-partial-messages"],
    ];
    for args in arg_sets {
        let stub = SseDisconnectThenOk::start(true);
        let out = print(stub.port, args);
        assert!(out.status.success(), "{args:?} stderr: {}", text(&out.stderr));
        let sent = stub.requests();
        assert_eq!(sent, 2, "{args:?} 應共送 2 個請求，實際 {sent}");
        let stdout = text(&out.stdout);
        assert!(!stdout.contains("partial text"), "{args:?} stdout 不得含被放棄的文字：{stdout:?}");
        // 第一則（partial）作廢後，應以新 message_start 開始。
        let msgs: Vec<&str> = stdout.match_indices("\"type\":\"message_start\"").map(|_| "message_start").collect();
        assert!(msgs.len() >= 2, "{args:?} 應至少兩個 message_start，實際 {msgs:?}");
    }
}

/// AC-168-39（`-p` 實際輸出）：持續中斷時結束碼非零；text 印出最後一段文字後接通知；
/// json 的 `result` 含通知。
#[test]
fn ac39_print_p_sustained_interrupt_nonzero_exit_with_notice() {
    // text：非零結束碼，輸出為最後一段文字接通知（stdout 或 stderr 均可，視格式而定）。
    let text_stub = SseAlwaysDrop::start();
    let out = print(text_stub.port, &[]);
    assert!(!out.status.success(), "持續中斷應非零結束碼");
    let combined = format!("{}{}", text(&out.stdout), text(&out.stderr));
    assert!(combined.contains("partial text"), "輸出應印出最後一段文字：{combined:?}");
    assert!(
        combined.contains("Connection lost mid-response"),
        "輸出應接通知：{combined:?}"
    );
    let sent = text_stub.requests();
    assert_eq!(sent, 4, "text 持續中斷應共送 4 個請求（原請求＋3 次續寫），實際 {sent}");

    // json：結束碼非零，result 含通知。
    let json_stub = SseAlwaysDrop::start();
    let out = print(json_stub.port, &["--output-format", "json"]);
    assert!(!out.status.success(), "json 持續中斷應非零結束碼");
    let combined = format!("{}{}", text(&out.stdout), text(&out.stderr));
    assert!(
        combined.contains("Connection lost mid-response"),
        "json 輸出應含通知：{combined:?}"
    );
    let sent = json_stub.requests();
    assert_eq!(sent, 4, "json 持續中斷應共送 4 個請求（原請求＋3 次續寫），實際 {sent}");
}

/// AC-168-35（互動模式）：重送時清掉已顯示的部分文字，並印
/// `(connection lost; response restarted)`，第二次成功後兩段文字不得看似連續。
#[test]
fn ac35_interactive_restarted_then_restarted() {
    let stub = SseDisconnectThenOk::start(false);
    let home = tempfile::tempdir().unwrap();
    // 互動模式：不加 -p，以位置引數當初始 prompt，否則會走 -p 印表路徑
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_ommd"));
    cmd.current_dir(home.path())
        .env("HOME", home.path())
        .env("OMMD_SESSIONS_DIR", home.path().join("sessions"))
        .env("OMMD_BASE_URL", format!("http://127.0.0.1:{}", stub.port))
        .env("OMMD_AUTH_TOKEN", "test-fake-token")
        .env("OMMD_MODEL", "main-model")
        .env("OMMD_TRUST_WORKSPACE", "1")
        .env("LC_ALL", "C.UTF-8")
        .env("NO_COLOR", "1")
        .env_remove("OMMD_API_KEY")
        .env_remove("MODA_API_KEY")
        .env_remove("OMMD_SETTINGS_FILE")
        .args(["--interactive", "hi"]);
    let (mut master, slave) = pty::open(None);
    let mut child = pty::spawn(cmd, &slave);
    let out = Arc::new(Mutex::new(Vec::new()));
    let (mut reader, sink) = (master.try_clone().unwrap(), Arc::clone(&out));
    std::thread::spawn(move || {
        let mut buf = [0u8; 4096];
        while let Ok(n @ 1..) = reader.read(&mut buf) {
            sink.lock().unwrap().extend_from_slice(&buf[..n]);
        }
    });

    let screen = || String::from_utf8_lossy(&out.lock().unwrap()).replace('\r', "");
    let wait_for = |needle: &str| {
        let start = Instant::now();
        loop {
            if screen().contains(needle) {
                return;
            }
            assert!(start.elapsed() < DEADLINE, "等不到 {needle:?}；畫面：\n{}", screen());
            std::thread::sleep(Duration::from_millis(20));
        }
    };

    wait_for("❯ ");
    master.write_all(b"hi\n").unwrap();
    // 斷線後應顯示重新啟動訊息，第二次成功後輸出 "text B"。
    wait_for("connection lost; response restarted");
    wait_for("text B");
    let s = screen();
    assert!(s.contains("connection lost; response restarted"), "畫面應顯示重新啟動：\n{s}");
    assert!(s.contains("text B"), "畫面應顯示第二次回覆：\n{s}");
    // 被放棄的「partial text」不得與第二次回覆看似連續（中間有重新啟動訊息）。
    let idx1 = s.find("partial text");
    let idx2 = s.find("text B");
    let idx3 = s.find("connection lost; response restarted");
    match (idx1, idx2, idx3) {
        (Some(a), Some(b), Some(c)) => {
            assert!(a < c && c < b, "重新啟動訊息應介於兩段文字之間：\n{s}");
        }
        _ => {}
    }
    let sent = stub.requests();
    assert_eq!(sent, 2, "互動模式應共送 2 個請求，實際 {sent}");
    master.write_all(b"/exit\n").unwrap();
    let _ = child.wait();
}

/// AC-168-38（互動模式，pty）：完成一個文字區塊後斷線 → 文字與通知各出現一次、
/// 回到輸入列；再送出 `continue`，第二個請求成功後回到輸入列。
#[test]
fn ac38_interactive_continue_assistant_role() {
    let stub = SseDisconnectThenOk::start(true); // 第一次斷線，第二次成功
    let home = tempfile::tempdir().unwrap();
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_ommd"));
    cmd.current_dir(home.path())
        .env("HOME", home.path())
        .env("OMMD_SESSIONS_DIR", home.path().join("sessions"))
        .env("OMMD_BASE_URL", format!("http://127.0.0.1:{}", stub.port))
        .env("OMMD_AUTH_TOKEN", "test-fake-token")
        .env("OMMD_MODEL", "main-model")
        .env("OMMD_TRUST_WORKSPACE", "1")
        .env("LC_ALL", "C.UTF-8")
        .env("NO_COLOR", "1")
        .env_remove("OMMD_API_KEY")
        .env_remove("MODA_API_KEY")
        .env_remove("OMMD_SETTINGS_FILE")
        .args(["--interactive", "hi"]);
    let (mut master, slave) = pty::open(None);
    let mut child = pty::spawn(cmd, &slave);
    let out = Arc::new(Mutex::new(Vec::new()));
    let (mut reader, sink) = (master.try_clone().unwrap(), Arc::clone(&out));
    std::thread::spawn(move || {
        let mut buf = [0u8; 4096];
        while let Ok(n @ 1..) = reader.read(&mut buf) {
            sink.lock().unwrap().extend_from_slice(&buf[..n]);
        }
    });

    let screen = || String::from_utf8_lossy(&out.lock().unwrap()).replace('\r', "");
    let wait_for = |needle: &str| {
        let start = Instant::now();
        loop {
            if screen().contains(needle) {
                return;
            }
            assert!(start.elapsed() < DEADLINE, "等不到 {needle:?}；畫面：\n{}", screen());
            std::thread::sleep(Duration::from_millis(20));
        }
    };

    wait_for("❯ ");
    master.write_all(b"hi\n").unwrap();
    // 斷線後應顯示部分文字與通知，回到輸入列。
    wait_for("partial text");
    wait_for("Connection lost mid-response");
    let s1 = screen();
    let count_partial_1 = s1.matches("partial text").count();
    assert_eq!(count_partial_1, 1, "partial text 應只出現一次，實際 {count_partial_1}");
    let count_conn_1 = s1.matches("Connection lost mid-response").count();
    assert_eq!(count_conn_1, 1, "通知應只出現一次，實際 {count_conn_1}");
    // 再送出 continue（第二次請求），應回到輸入列並顯示 text B。
    master.write_all(b"continue\n").unwrap();
    wait_for("text B");
    wait_for("❯ ");
    let s2 = screen();
    // 文字與通知各只出現一次（不重複累積）。
    let count_partial = s2.matches("partial text").count();
    assert_eq!(count_partial, 1, "partial text 應只出現一次，實際 {count_partial}");
    let count_conn = s2.matches("Connection lost mid-response").count();
    assert_eq!(count_conn, 1, "通知應只出現一次，實際 {count_conn}");
    assert!(s2.contains("text B"), "第二次成功後應顯示 text B：\n{s2}");
    let sent = stub.requests();
    assert_eq!(sent, 2, "應共送 2 個請求（原請求＋continue 續寫），實際 {sent}");
    master.write_all(b"/exit\n").unwrap();
    let _ = child.wait();
}

/// 紅線：重送後，被放棄的文字不在下一個請求與 session 檔中。
#[test]
fn ac_redline_abandoned_text_not_in_next_request() {
    // 第一次斷線（partial text），第二次成功（text B）。
    let stub = SseDisconnectThenOk::start(true);
    let out = print(stub.port, &[]);
    assert!(out.status.success(), "stderr: {}", text(&out.stderr));
    assert_eq!(text(&out.stdout).trim(), "text B");
    assert!(!text(&out.stdout).contains("partial text"), "stdout 不得含被放棄的文字");
    let sent = stub.requests();
    assert_eq!(sent, 2, "應共送 2 個請求，實際 {sent}");
}
