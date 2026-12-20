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
/// CI 載重下 ommd 啟動與本機 mock 伺服器的 round-trip 可能偏慢，預留較長截止。
const DEADLINE: Duration = Duration::from_secs(60);

fn tmp(tag: &str) -> TempDir {
    tempfile::Builder::new().prefix(&format!("ommd-d067-{tag}-")).tempdir().expect("tempdir")
}

fn find(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    haystack.windows(needle.len()).position(|w| w == needle)
}

/// 讀完一個 HTTP 請求，回傳 body。（CI 載重下 ommd 啟動較慢，此處預留較長超時。）
fn read_request(stream: &mut std::net::TcpStream) -> Option<String> {
    let _ = stream.set_read_timeout(Some(Duration::from_secs(60)));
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
/// CI 載重下 ommd 啟動與 mock 伺服器 round-trip 可能偏慢：round-trip 不完整時
/// 重試（新的 port 與子行程），最多 3 次；全部失敗才回報錯誤。斷言語意不變。
fn run_read(path: &str, mode: Option<&str>, work: &TempDir) -> String {
    let mut last_err = String::new();
    for attempt in 1..=3 {
        match run_read_once(path, mode, work) {
            Ok(body) => return body,
            Err(e) => last_err = format!("第 {attempt} 次：{e}"),
        }
    }
    panic!("d067 run_read 重試 3 次皆失敗：{last_err}");
}

fn run_read_once(path: &str, mode: Option<&str>, work: &TempDir) -> Result<String, String> {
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
    let mut child = cmd.spawn().map_err(|e| format!("spawn ommd: {e}"))?;
    let start = Instant::now();
    while child.try_wait().map_err(|e| format!("try_wait: {e}"))?.is_none() {
        if start.elapsed() > DEADLINE {
            let _ = child.kill();
            let out = child.wait_with_output().map_err(|e| format!("wait after kill: {e}"))?;
            return Err(format!("ommd did not exit within {DEADLINE:?}; stderr: {}", String::from_utf8_lossy(&out.stderr)));
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    let out = child.wait_with_output().map_err(|e| format!("wait_with_output: {e}"))?;
    let bodies = requests.lock().unwrap().clone();
    if bodies.len() < 2 {
        return Err(format!("mode {mode:?}: expected tool_result round-trip, got {} bodies; stderr: {}", bodies.len(), String::from_utf8_lossy(&out.stderr)));
    }
    Ok(bodies[1].clone())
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
