//! SA-053（REQ-053 AC-053-04）：`/teleport` 返回原會話；`-p --teleport` 送出請求。
//!
//! 所有流量導向 127.0.0.1 stub；HOME 與 sessions 目錄為 tempdir。

use std::io::{Read, Write};
use std::net::TcpListener;
use std::path::Path;
use std::process::{Command, Output, Stdio};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tempfile::TempDir;

const BIN: &str = env!("CARGO_BIN_EXE_ommd");
const B: &str = "05300000-0000-4000-8000-00000000000b";
const C: &str = "05300000-0000-4000-8000-00000000000c";

type Bodies = Arc<Mutex<Vec<String>>>;

fn find(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    haystack.windows(needle.len()).position(|w| w == needle)
}

/// Stub：每個 POST 都回固定文字並記下請求 body；GET /v1/models 回清單。
fn start_stub() -> (u16, Bodies) {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind stub");
    let port = listener.local_addr().expect("addr").port();
    let bodies = Bodies::default();
    let seen = bodies.clone();
    std::thread::spawn(move || {
        for stream in listener.incoming().take(64) {
            let Ok(mut stream) = stream else { break };
            let _ = stream.set_read_timeout(Some(Duration::from_secs(10)));
            let mut buf = Vec::new();
            let mut tmp = [0u8; 8192];
            while let Ok(n) = stream.read(&mut tmp) {
                if n == 0 {
                    break;
                }
                buf.extend_from_slice(&tmp[..n]);
                if let Some(pos) = find(&buf, b"\r\n\r\n") {
                    let head = String::from_utf8_lossy(&buf[..pos]).to_lowercase();
                    let cl: usize = head
                        .lines()
                        .find_map(|l| l.strip_prefix("content-length:"))
                        .and_then(|v| v.trim().parse().ok())
                        .unwrap_or(0);
                    if buf.len() >= pos + 4 + cl {
                        break;
                    }
                }
            }
            let request = String::from_utf8_lossy(&buf).into_owned();
            let body = if request.starts_with("GET") {
                r#"{"data":[{"id":"stub"}]}"#.to_string()
            } else {
                seen.lock().expect("lock").push(request);
                serde_json::json!({
                    "id": "msg_stub", "type": "message", "role": "assistant", "model": "stub",
                    "content": [{"type": "text", "text": "STUB_REPLY"}],
                    "stop_reason": "end_turn", "usage": {"input_tokens": 1, "output_tokens": 1}
                })
                .to_string()
            };
            let resp = format!(
                "HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}",
                body.len()
            );
            let _ = stream.write_all(resp.as_bytes());
        }
    });
    (port, bodies)
}

/// 以 piped stdin 送入 `input` 後 EOF。
fn run(home: &Path, port: u16, args: &[&str], input: &str) -> Output {
    let mut child = Command::new(BIN)
        .args(["--prompt-suggestions", "false", "--model", "stub"])
        .args(args)
        .current_dir(home)
        .env_clear()
        .env("PATH", std::env::var_os("PATH").unwrap_or_default())
        .env("HOME", home)
        .env("OMMD_SESSIONS_DIR", home.join("sessions"))
        .env("OMMD_MEMORY_DIR", home.join("memory"))
        .env("OMMD_BASE_URL", format!("http://127.0.0.1:{port}"))
        .env("OMMD_AUTH_TOKEN", "test-fake-token")
        .env("OMMD_TRUST_WORKSPACE", "1")
        .env("OMMD_MODEL", "stub")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn ommd");
    child.stdin.take().expect("stdin").write_all(input.as_bytes()).expect("write stdin");
    child.wait_with_output().expect("wait")
}

/// 建立含 B、C 兩個既有會話的 HOME。
fn home_with_targets(port: u16) -> TempDir {
    let home = TempDir::with_prefix("ommd-sa053-").expect("home");
    for (id, message) in [(B, "marker-of-b"), (C, "marker-of-c")] {
        run(home.path(), port, &["--interactive", "--session-id", id], &format!("{message}\n/exit\n"));
    }
    home
}

/// 一般啟動跑 `input`，回傳最後一個請求與 stdout。
fn last_request(input: &str) -> (String, String) {
    let (port, bodies) = start_stub();
    let home = home_with_targets(port);
    let out = run(home.path(), port, &["--interactive"], input);
    let last = bodies.lock().expect("lock").last().cloned().expect("a request");
    (last, String::from_utf8_lossy(&out.stdout).into_owned())
}

#[test]
fn teleport_returns_to_the_session_started_normally() {
    let (request, stdout) = last_request(&format!("origin-first\n/teleport {B}\n/teleport\norigin-second\n/exit\n"));
    assert!(stdout.contains("已返回原會話"), "{stdout}");
    assert!(request.contains("origin-first") && request.contains("origin-second"), "{request}");
    assert!(!request.contains("marker-of-b"), "{request}");

    // 對照：不返回時，下一輪送出 B 的歷史。
    let (request, _) = last_request(&format!("origin-first\n/teleport {B}\nin-target\n/exit\n"));
    assert!(request.contains("marker-of-b") && !request.contains("origin-first"), "{request}");
}

#[test]
fn teleport_returns_to_an_origin_without_messages() {
    let (request, stdout) = last_request(&format!("/teleport {B}\n/teleport\norigin-only\n/exit\n"));
    assert!(stdout.contains("已返回原會話"), "{stdout}");
    assert!(request.contains("origin-only") && !request.contains("marker-of-b"), "{request}");
}

/// REQ-053 沒有規定連續傳送：返回前一個會話（B），不是最初的會話。
#[test]
fn chained_teleport_returns_to_the_previous_target() {
    let (request, _) = last_request(&format!("origin-first\n/teleport {B}\n/teleport {C}\n/teleport\nafter\n/exit\n"));
    assert!(request.contains("marker-of-b") && request.contains("after"), "{request}");
    assert!(!request.contains("marker-of-c") && !request.contains("origin-first"), "{request}");
}

#[test]
fn print_teleport_sends_the_prompt_with_the_target_history() {
    let (port, bodies) = start_stub();
    let home = home_with_targets(port);
    let before = bodies.lock().expect("lock").len();

    // 對照：沒有 `-p` 只印提示、不送請求。
    let out = run(home.path(), port, &["--teleport", B], "piped-question\n");
    assert!(out.status.success(), "{out:?}");
    assert!(String::from_utf8_lossy(&out.stderr).contains("以互動式啟動即可繼續"), "{out:?}");
    assert_eq!(bodies.lock().expect("lock").len(), before);

    let out = run(home.path(), port, &["-p", "--teleport", B], "piped-question\n");
    assert!(out.status.success(), "{out:?}");
    assert!(String::from_utf8_lossy(&out.stdout).contains("STUB_REPLY"), "{out:?}");
    let request = bodies.lock().expect("lock").last().cloned().expect("a request");
    assert!(request.contains("marker-of-b") && request.contains("piped-question"), "{request}");
}
