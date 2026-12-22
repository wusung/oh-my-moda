//! D-036 Redo: `ommd -p` must not leave stdio MCP servers behind.
//!
//! A scripted mock model makes ommd call the fake MCP server's `sleep` tool.
//! The server runs in "linger" mode (ignores stdin EOF) and the call times
//! out (MCP_TOOL_TIMEOUT=1000) while the server is still sleeping, so the
//! tool is still running when ommd finishes and leaves via
//! `std::process::exit(0)`. Its PID must not exist afterwards.
#![cfg(unix)]

use std::io::{Read, Write};
use std::net::TcpListener;
use std::path::Path;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

const BIN: &str = env!("CARGO_BIN_EXE_ommd");
const FAKE: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../oh-my-moda-mcp/tests/fixtures/fake_mcp_server.py"
);

/// Mock Messages API: answers each request with the next scripted body.
fn start_mock(responses: Vec<String>) -> u16 {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    std::thread::spawn(move || {
        let mut idx = 0usize; // D-060：ommd 先打 GET /v1/models 取模型上限；回 404（＝清單沒有上限），不佔腳本回覆
        for stream in listener.incoming().take(10) {
            let Ok(mut stream) = stream else { break };
            let _ = stream.set_read_timeout(Some(Duration::from_secs(10)));
            if read_request(&mut stream) {
                // D-060：ommd 先打 GET /v1/models 取模型上限；回 404（＝清單沒有上限），不佔腳本回覆
                let _ = stream.write_all(b"HTTP/1.1 404 Not Found\r\ncontent-type: application/json\r\ncontent-length: 2\r\nconnection: close\r\n\r\n{}");
                let _ = stream.flush();
                continue;
            }
            let body = responses
                .get(idx)
                .cloned()
                .unwrap_or_else(|| text_response("(mock script exhausted)"));
            idx += 1;
            let resp = format!(
                "HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{}",
                body.len(),
                body
            );
            let _ = stream.write_all(resp.as_bytes());
        }
    });
    port
}

/// 回傳是否為 GET（D-060）。
fn read_request(stream: &mut std::net::TcpStream) -> bool {
    let mut buf = Vec::new();
    let mut tmp = [0u8; 8192];
    loop {
        match stream.read(&mut tmp) {
            Ok(0) | Err(_) => return buf.starts_with(b"GET "),
            Ok(n) => buf.extend_from_slice(&tmp[..n]),
        }
        let text = String::from_utf8_lossy(&buf).to_string();
        let Some(head_end) = text.find("\r\n\r\n") else {
            continue;
        };
        let len = text[..head_end]
            .lines()
            .find_map(|l| {
                l.to_ascii_lowercase()
                    .strip_prefix("content-length:")
                    .map(|v| v.trim().parse().unwrap_or(0))
            })
            .unwrap_or(0usize);
        if buf.len() >= head_end + 4 + len {
            return buf.starts_with(b"GET ");
        }
    }
}

fn tool_use_response(input: serde_json::Value) -> String {
    serde_json::json!({
        "id": "msg_mock", "type": "message", "role": "assistant", "model": "mock",
        "content": [{"type": "tool_use", "id": "toolu_1", "name": "mcp", "input": input}],
        "stop_reason": "tool_use", "usage": {"input_tokens": 1, "output_tokens": 1}
    })
    .to_string()
}

fn text_response(text: &str) -> String {
    serde_json::json!({
        "id": "msg_mock", "type": "message", "role": "assistant", "model": "mock",
        "content": [{"type": "text", "text": text}],
        "stop_reason": "end_turn", "usage": {"input_tokens": 1, "output_tokens": 1}
    })
    .to_string()
}

fn alive(pid: i32) -> bool {
    // SAFETY: signal 0 only checks existence／permission.
    unsafe { libc::kill(pid, 0) == 0 }
}

fn write_mcp_config(dir: &Path) -> std::path::PathBuf {
    let cfg = serde_json::json!({"mcpServers": {"t": {
        "command": "python3",
        "args": ["-I", FAKE, "linger"],
        "env": {
            "FAKE_MCP_PID_FILE": dir.join("pid").to_str().unwrap(),
            "FAKE_MCP_SLEEP_LOG": dir.join("sleep.log").to_str().unwrap(),
            "FAKE_MCP_SLEEP_SECS": "30"
        }
    }}});
    let path = dir.join("mcp.json");
    std::fs::write(&path, cfg.to_string()).unwrap();
    path
}

#[test]
fn print_mode_exit_kills_lingering_mcp_server_with_tool_running() {
    let work = tempfile::tempdir().unwrap();
    let home = tempfile::tempdir().unwrap();
    let memory = tempfile::tempdir().unwrap();
    let mcp_config = write_mcp_config(work.path());
    let port = start_mock(vec![
        tool_use_response(
            serde_json::json!({"operation": "call_tool", "server_name": "t", "tool_name": "sleep", "tool_args": {}}),
        ),
        text_response("D036-DONE"),
    ]);

    let output = Command::new(BIN)
        .current_dir(work.path())
        .env("HOME", home.path())
        .env("OMMD_MEMORY_DIR", memory.path())
        .env("OMMD_BASE_URL", format!("http://127.0.0.1:{port}"))
        .env("OMMD_AUTH_TOKEN", "test-fake-token")
        .env("OMMD_MODEL", "moda") // D-064: no implicit default model
        .env("MCP_TOOL_TIMEOUT", "1000")
        .env_remove("OMMD_API_KEY")
        .env_remove("MODA_API_KEY")
        .env_remove("OMMD_SETTINGS_FILE")
        .args([
            "-p",
            "call sleep on server t",
            "--permission-prompts",
            "auto",
        ])
        .arg("--mcp-config")
        .arg(&mcp_config)
        .stdin(Stdio::null())
        .output()
        .unwrap();

    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        output.status.success(),
        "ommd failed: {:?}\nstdout: {stdout}\nstderr: {stderr}",
        output.status
    );
    assert!(
        stdout.contains("D036-DONE"),
        "stdout: {stdout}\nstderr: {stderr}"
    );
    assert!(
        work.path().join("sleep.log").exists(),
        "the sleep tool must have started; stderr: {stderr}"
    );
    let pid: i32 = std::fs::read_to_string(work.path().join("pid"))
        .unwrap()
        .trim()
        .parse()
        .unwrap();
    let deadline = Instant::now() + Duration::from_secs(2);
    while alive(pid) {
        if Instant::now() >= deadline {
            // SAFETY: clean up the leaked server before failing.
            unsafe { libc::kill(pid, libc::SIGKILL) };
            panic!("MCP server {pid} still alive 2 s after `ommd -p` exited");
        }
        std::thread::sleep(Duration::from_millis(20));
    }
}
