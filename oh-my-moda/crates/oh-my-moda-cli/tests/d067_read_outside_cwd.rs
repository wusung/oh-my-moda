//! D-067：`-p` 在 default／acceptEdits／plan 下讀取工作目錄外的檔案被拒（無 prompt handler），
//! tool_result 含 CC 對標訊息 `requested permissions to read from`；cwd 內讀取照常執行。
//!
//! 模型為 127.0.0.1 上的腳本化 stub（假 token），HOME 為 tempdir；cwd 外讀取目標只用 `/etc/hostname`。

use std::io::{Read, Write};
use std::net::TcpListener;
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use tempfile::TempDir;

const BIN: &str = env!("CARGO_BIN_EXE_ommd");
const DEADLINE: Duration = Duration::from_secs(20);

fn tmp(tag: &str) -> TempDir {
    tempfile::Builder::new().prefix(&format!("ommd-d067-{tag}-")).tempdir().expect("tempdir")
}

fn find(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    haystack.windows(needle.len()).position(|w| w == needle)
}

/// 讀完一個 HTTP 請求，回傳 body。
fn read_request(stream: &mut std::net::TcpStream) -> Option<String> {
    let _ = stream.set_read_timeout(Some(Duration::from_secs(10)));
    let mut buf = Vec::new();
    let mut chunk = [0u8; 8192];
    loop {
        let n = stream.read(&mut chunk).ok()?;
        if n == 0 {
            break;
        }
        buf.extend_from_slice(&chunk[..n]);
        if let Some(pos) = find(&buf, b"\r\n\r\n") {
            let headers = String::from_utf8_lossy(&buf[..pos]).to_ascii_lowercase();
            let len: usize = headers
                .lines()
                .find_map(|l| l.strip_prefix("content-length:"))
                .and_then(|v| v.trim().parse().ok())
                .unwrap_or(0);
            if buf.len() >= pos + 4 + len {
                break;
            }
        }
    }
    let pos = find(&buf, b"\r\n\r\n")?;
    Some(String::from_utf8_lossy(&buf[pos + 4..]).to_string())
}

/// 依序回覆 `responses`，記錄每個請求 body。
fn start_mock(responses: Vec<String>) -> (u16, Arc<Mutex<Vec<String>>>) {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
    let port = listener.local_addr().unwrap().port();
    let requests = Arc::new(Mutex::new(Vec::new()));
    let reqs = Arc::clone(&requests);
    std::thread::spawn(move || {
        for (idx, stream) in listener.incoming().take(16).enumerate() {
            let Ok(mut stream) = stream else { break };
            if let Some(body) = read_request(&mut stream) {
                reqs.lock().unwrap().push(body);
            }
            let body = responses.get(idx).cloned().unwrap_or_else(|| message(serde_json::json!([{"type": "text", "text": "done"}]), "end_turn"));
            let resp = format!(
                "HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}",
                body.len()
            );
            let _ = stream.write_all(resp.as_bytes());
        }
    });
    (port, requests)
}

fn message(content: serde_json::Value, stop: &str) -> String {
    serde_json::json!({
        "id": "msg_mock", "type": "message", "role": "assistant", "model": "mock",
        "content": content, "stop_reason": stop,
        "usage": {"input_tokens": 1, "output_tokens": 1}
    })
    .to_string()
}

fn read_call(path: &str) -> String {
    message(serde_json::json!([{"type": "tool_use", "id": "toolu_1", "name": "read", "input": {"path": path}}]), "tool_use")
}

/// 以 `--print` 跑一輪 read，回傳第二個模型請求（帶 tool_result）的 body。
fn run_read(path: &str, mode: Option<&str>, work: &TempDir) -> String {
    let home = tmp("home");
    let (port, requests) = start_mock(vec![read_call(path), message(serde_json::json!([{"type": "text", "text": "FINAL"}]), "end_turn")]);
    let mut cmd = Command::new(BIN);
    cmd.arg("--print").arg("read the file then reply")
        .env("HOME", home.path())
        .env("OMMD_MEMORY_DIR", home.path().join("memory"))
        .env("OMMD_BASE_URL", format!("http://127.0.0.1:{port}"))
        .env("OMMD_AUTH_TOKEN", "test-fake-token")
        .env("OMMD_MODEL", "moda")
        .env_remove("OMMD_API_KEY")
        .env_remove("MODA_API_KEY")
        .env_remove("OMMD_SETTINGS_FILE")
        .env_remove("OMMD_MANAGED_SETTINGS_FILE")
        .current_dir(work.path())
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    if let Some(m) = mode {
        cmd.arg("--permission-mode").arg(m);
    }
    let mut child = cmd.spawn().expect("spawn ommd");
    let start = Instant::now();
    while child.try_wait().expect("try_wait").is_none() {
        if start.elapsed() > DEADLINE {
            let _ = child.kill();
            panic!("ommd did not exit within {DEADLINE:?}");
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    let out = child.wait_with_output().expect("output");
    let bodies = requests.lock().unwrap().clone();
    assert!(bodies.len() >= 2, "mode {mode:?}: expected tool_result round-trip; stderr: {}", String::from_utf8_lossy(&out.stderr));
    bodies[1].clone()
}

#[test]
fn print_read_outside_cwd_denied_with_cc_message() {
    let work = tmp("work");
    for mode in [None, Some("default"), Some("acceptEdits"), Some("plan")] {
        let second = run_read("/etc/hostname", mode, &work);
        assert!(
            second.contains("requested permissions to read from"),
            "mode {mode:?}: tool_result must carry the CC read-permission message; got: {second}"
        );
        assert!(second.contains("/etc/hostname"), "mode {mode:?}: message names the path; got: {second}");
    }
}

#[test]
fn print_read_inside_cwd_runs() {
    let work = tmp("work");
    std::fs::write(work.path().join("inside.txt"), "D067-INSIDE-MARKER").unwrap();
    for mode in [None, Some("acceptEdits"), Some("plan")] {
        let second = run_read("inside.txt", mode, &work);
        assert!(second.contains("D067-INSIDE-MARKER"), "mode {mode:?}: cwd read must run; got: {second}");
        assert!(!second.contains("requested permissions to read from"), "mode {mode:?}: got: {second}");
    }
}
