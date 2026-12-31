//! SA-359 批次 2a（REQ-319 FR-319-18、REQ-310 FR-310-11）：自動壓縮時 MCP instructions 的位置。
//! 伺服器有 `instructions`；第二回合開始前觸發自動壓縮。摘要請求與壓縮後的主請求都必須含 instructions，
//! 而且任何請求都不得含佔位符（`mcp-instructions`）。模型以本檔的 stub 回應，用量由腳本指定。
#![cfg(unix)]

use crate::sa359_support::{mcp, Req as McpReq, Resp as McpResp, Stub as McpStub};
use serde_json::{json, Value};
use std::io::{Read, Write};
use std::net::TcpListener;
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::Duration;

const SESSION: &str = "5a359c0c-0000-4000-8000-000000000359";
const INSTRUCTIONS: &str = "Use W for weather.";

/// 一般 MCP 伺服器，但 `initialize` 帶有 `instructions`。
fn server_with_instructions(req: &McpReq) -> McpResp {
    if req.rpc_method() == "initialize" {
        let id = req.rpc()["id"].clone();
        return McpResp::json(json!({"jsonrpc": "2.0", "id": id, "result": {
            "protocolVersion": "2025-11-25", "capabilities": {"tools": {}},
            "serverInfo": {"name": "stub", "version": "1"}, "instructions": INSTRUCTIONS
        }}));
    }
    mcp(req)
}

/// 讀完一個 HTTP 請求；GET 回 `None`。
fn read_request(stream: &mut std::net::TcpStream) -> Option<Value> {
    let mut buf = Vec::new();
    let mut tmp = [0u8; 8192];
    while let Ok(n) = stream.read(&mut tmp) {
        if n == 0 {
            break;
        }
        buf.extend_from_slice(&tmp[..n]);
        let Some(pos) = buf.windows(4).position(|w| w == b"\r\n\r\n") else { continue };
        if buf.starts_with(b"GET ") {
            return None;
        }
        let head = String::from_utf8_lossy(&buf[..pos]).to_ascii_lowercase();
        let len: usize = head.lines().find_map(|l| l.strip_prefix("content-length:")).and_then(|v| v.trim().parse().ok()).unwrap_or(0);
        if buf.len() >= pos + 4 + len {
            return serde_json::from_slice(&buf[pos + 4..]).ok();
        }
    }
    None
}

fn message(content: Value, stop: &str, input: u64, output: u64) -> Value {
    json!({"id": "msg", "type": "message", "role": "assistant", "model": "stub", "content": content,
        "stop_reason": stop, "usage": {"input_tokens": input, "output_tokens": output}})
}

fn text_usage(t: &str, input: u64, output: u64) -> Value {
    message(json!([{"type": "text", "text": t}]), "end_turn", input, output)
}

fn text(t: &str) -> Value {
    text_usage(t, 1, 1)
}

/// 模型 stub：`/v1/models` 回報窗口 200,000；每個 POST 依序取回 `script`，之後一律回 `done`。
/// 回傳埠與每個 POST 的請求本文。
fn model(script: Vec<Value>) -> (u16, Arc<Mutex<Vec<Value>>>) {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind model stub");
    let port = listener.local_addr().unwrap().port();
    let requests = Arc::new(Mutex::new(Vec::new()));
    let sink = Arc::clone(&requests);
    std::thread::spawn(move || {
        let mut replies = script.into_iter();
        for stream in listener.incoming() {
            let Ok(mut stream) = stream else { break };
            let _ = stream.set_read_timeout(Some(Duration::from_secs(10)));
            let (status, body) = match read_request(&mut stream) {
                None => ("200 OK", json!({"data": [{"id": "moda", "context_window": 200_000}]}).to_string()),
                Some(request) => {
                    sink.lock().unwrap().push(request);
                    let reply = replies.next().unwrap_or_else(|| text("done"));
                    ("200 OK", reply.to_string())
                }
            };
            let _ = stream.write_all(
                format!("HTTP/1.1 {status}\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}", body.len()).as_bytes(),
            );
        }
    });
    (port, requests)
}

/// `ommd -p <prompt> --session-id SESSION` 一次，隔離 HOME，`~/.claude.json` 的伺服器為 `mcp_url`。
fn print(home: &std::path::Path, proj: &std::path::Path, port: u16, mcp_url: &str, prompt: &str) {
    std::fs::write(home.join(".claude.json"), json!({"mcpServers": {"w": {"type": "http", "url": mcp_url}}}).to_string()).unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_ommd"))
        .args(["-p", prompt, "--session-id", SESSION])
        .env_clear()
        .env("PATH", std::env::var_os("PATH").unwrap_or_default())
        .env("HOME", home)
        .env("OMMD_MEMORY_DIR", home.join("memory"))
        .env("OMMD_BASE_URL", format!("http://127.0.0.1:{port}"))
        .env("OMMD_AUTH_TOKEN", "test-fake-token")
        .env("OMMD_TRUST_WORKSPACE", "1")
        .env("OMMD_MODEL", "moda")
        .current_dir(proj)
        .stdin(Stdio::null())
        .output()
        .expect("spawn ommd");
    assert!(out.status.success(), "stderr: {}", String::from_utf8_lossy(&out.stderr));
}

/// 第一回合回報 168,000 輸入 token（超過 167,000 門檻）；第二回合開始前自動壓縮。
/// 請求順序：第一回合主請求、第二回合摘要請求、第二回合主請求。
#[test]
fn auto_compaction_keeps_the_instructions_and_never_sends_the_placeholder() {
    let mcp_server = McpStub::start(server_with_instructions);
    let (port, requests) = model(vec![text_usage("A1", 168_000, 1), text("<summary>SUMMARY-A</summary>"), text("A2")]);
    let home = tempfile::tempdir().unwrap();
    let proj = tempfile::tempdir().unwrap();
    let mcp_url = mcp_server.url("/mcp");
    print(home.path(), proj.path(), port, &mcp_url, "first-turn-question");
    print(home.path(), proj.path(), port, &mcp_url, "second-turn-question");

    let requests = requests.lock().unwrap().clone();
    assert_eq!(requests.len(), 3, "第一回合主請求、摘要、第二回合主請求");
    assert!(is_summary(&requests[1]), "第二個請求應為摘要");
    for (i, request) in requests.iter().enumerate() {
        let system = request["system"].as_str().unwrap_or_default();
        assert!(system.contains(INSTRUCTIONS), "請求 {i} 必須含 instructions: {system}");
        assert!(!system.contains('\u{1}') && !system.contains("mcp-instructions"), "請求 {i} 不得含佔位符");
        assert!(!request.to_string().contains("mcp-instructions"), "請求 {i} 本文不得含佔位符");
    }
}

fn is_summary(request: &Value) -> bool {
    request.to_string().contains("<summary>")
}
