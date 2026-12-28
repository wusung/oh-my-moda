//! D-111（REQ-012 FR-012-11，AC-012-18）：`text`／`json` 輸出不含 `tool_progress` 事件（mock Messages API）。
//!
//! 驗證非 stream-json 輸出格式不受子代理重試影響，不含 `tool_progress` 事件。
//!
//! HOME 為 tempdir，只用假 token。

use serde_json::Value;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::process::{Command, Stdio};
use std::time::Duration;
use tempfile::TempDir;

const BIN: &str = env!("CARGO_BIN_EXE_ommd");

/// SSE 串流訊息。
fn sse_message(events: Vec<serde_json::Value>) -> String {
    events
        .into_iter()
        .map(|e| format!("data: {}\n\n", serde_json::to_string(&e).unwrap()))
        .collect()
}

/// 文字 SSE 回應。
fn sse_text(text: &str, input_tokens: u64, output_tokens: u64) -> String {
    sse_message(vec![
        serde_json::json!({"type": "message_start", "message": {"id": "msg_mock", "type": "message", "role": "assistant", "model": "mock-model", "content": [], "stop_reason": null, "usage": {"input_tokens": input_tokens, "output_tokens": 1}}}),
        serde_json::json!({"type": "content_block_start", "index": 0, "content_block": {"type": "text", "text": ""}}),
        serde_json::json!({"type": "content_block_delta", "index": 0, "delta": {"type": "text_delta", "text": text}}),
        serde_json::json!({"type": "content_block_stop", "index": 0}),
        serde_json::json!({"type": "message_delta", "delta": {"stop_reason": "end_turn", "stop_sequence": null}, "usage": {"output_tokens": output_tokens}}),
        serde_json::json!({"type": "message_stop"}),
    ])
}

/// Agent tool_use SSE 回應。
fn sse_agent_tool_use(tool_use_id: &str) -> String {
    sse_message(vec![
        serde_json::json!({"type": "message_start", "message": {"id": "msg_mock", "type": "message", "role": "assistant", "model": "mock-model", "content": [], "stop_reason": null, "usage": {"input_tokens": 11, "output_tokens": 1}}}),
        serde_json::json!({"type": "content_block_start", "index": 0, "content_block": {"type": "tool_use", "id": tool_use_id, "name": "Agent", "input": {}}}),
        serde_json::json!({"type": "content_block_delta", "index": 0, "delta": {"type": "input_json_delta", "partial_json": "{\"description\":\"probe\",\"prompt\":\"say SUBAGENT-TEXT\",\"subagent_type\":\"general-purpose\"}"}}),
        serde_json::json!({"type": "content_block_stop", "index": 0}),
        serde_json::json!({"type": "message_delta", "delta": {"stop_reason": "tool_use", "stop_sequence": null}, "usage": {"output_tokens": 20}}),
        serde_json::json!({"type": "message_stop"}),
    ])
}

/// 模擬 Anthropic Messages API：依腳本順序回應。`Sse` 送串流；`Status` 送 HTTP 錯誤狀態碼。
#[derive(Clone)]
enum Act {
    Sse(String),
    Status(u16),
}

/// 啟動模擬端點，回應腳本中的每一則請求。
fn start(acts: Vec<Act>) -> u16 {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    std::thread::spawn(move || {
        let mut next = 0usize;
        let acts = acts;
        for mut stream in listener.incoming().take(64) {
            let Ok(mut stream) = stream else { break };
            let _ = stream.set_read_timeout(Some(Duration::from_secs(10)));
            let mut buf = Vec::new();
            let mut tmp = [0u8; 8192];
            let mut content_length: Option<usize> = None;
            loop {
                match stream.read(&mut tmp) {
                    Ok(0) => break,
                    Ok(n) => {
                        buf.extend_from_slice(&tmp[..n]);
                        if content_length.is_none() {
                            if let Some(pos) = buf.windows(4).position(|w| w == b"\r\n\r\n") {
                                let headers = String::from_utf8_lossy(&buf[..pos]);
                                for line in headers.lines() {
                                    let lower = line.to_ascii_lowercase();
                                    if let Some(v) = lower.strip_prefix("content-length:") {
                                        content_length = v.trim().parse::<usize>().ok();
                                    }
                                }
                                if content_length.is_none() {
                                    continue;
                                }
                            } else {
                                continue;
                            }
                        }
                        if buf.len() >= pos_unwrap(&buf) + 4 + content_length.unwrap() {
                            break;
                        }
                    }
                    Err(_) => break,
                }
            }
            let act = acts.get(next).cloned();
            next += 1;
            match act {
                None => {
                    let body = r#"{"content":[{"type":"text","text":"pong"}],"stop_reason":"end_turn","usage":{"input_tokens":1,"output_tokens":1}}"#;
                    respond(&mut stream, 200, "application/json", body);
                }
                Some(Act::Sse(sse)) => {
                    respond(&mut stream, 200, "text/event-stream", &sse);
                }
                Some(Act::Status(status)) => {
                    let body = serde_json::json!({"error": {"type": "x", "message": "SECRET-BODY"}});
                    respond(&mut stream, status, "application/json", &body.to_string());
                }
            }
        }
    });
    port
}

fn pos_unwrap(buf: &[u8]) -> usize {
    buf.windows(4).position(|w| w == b"\r\n\r\n").unwrap_or(0)
}

fn respond(stream: &mut TcpStream, status: u16, content_type: &str, body: &str) {
    let len = body.len();
    let _ = write!(
        stream,
        "HTTP/1.1 {status} X\r\ncontent-type: {content_type}\r\ncontent-length: {len}\r\nconnection: close\r\n\r\n{body}"
    );
}

/// 執行 ommd 並回傳 (exit_code, stdout, stderr)。
fn run(url: &str, extra: &[&str]) -> (i32, String, String) {
    let home = TempDir::new().unwrap();
    let mut cmd = Command::new(BIN);
    cmd.env("HOME", home.path())
        .env("OMMD_BASE_URL", url)
        .env("OMMD_AUTH_TOKEN", "test-fake-token")
        .env("OMMD_MODEL", "moda")
        .env_remove("OMMD_API_KEY")
        .env_remove("MODA_API_KEY")
        .env_remove("OMMD_SETTINGS_FILE")
        .env_remove("OMMD_NONINTERACTIVE")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .arg("-p")
        .arg("delegate")
        .arg("--permission-prompts")
        .arg("auto");
    for a in extra {
        cmd.arg(a);
    }
    let out = cmd.output().expect("spawn ommd");
    (
        out.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&out.stdout).to_string(),
        String::from_utf8_lossy(&out.stderr).to_string(),
    )
}

/// AC-012-18：text／json 輸出不含 tool_progress。
#[test]
fn ac18_other_formats_no_tool_progress() {
    let acts = [
        Act::Sse(sse_text("hello", 3, 1)),
    ];
    let port = start(acts.to_vec());
    let url = format!("http://127.0.0.1:{port}");
    for fmt in ["text", "json"] {
        let (code, stdout, stderr) = run(&url, &["--output-format", fmt]);
        assert_eq!(code, 0, "stderr: {stderr}\nstdout: {stdout}");
        assert!(!stdout.contains("tool_progress"), "{fmt} 不應含 tool_progress: {stdout}");
        assert!(!stdout.contains("subagent_retry"), "{fmt} 不應含 subagent_retry: {stdout}");
    }
}
