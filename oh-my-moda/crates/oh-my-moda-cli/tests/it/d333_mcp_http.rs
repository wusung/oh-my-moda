//! D-333 commit 3：`-p` 呼叫新版 HTTP MCP 伺服器的工具並取得結果。
//! 本機串流 HTTP stub 做為 MCP 伺服器，不連外部網路。

use crate::sa305_support::run;
use serde_json::{json, Value};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::{Arc, Mutex};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;

#[derive(Default)]
struct StubState {
    discover_seen: AtomicUsize,
    call_seen: AtomicUsize,
}

/// 本機 HTTP MCP stub：每條連線處理一個 JSON-RPC 請求並回應。
fn start_stub() -> (u16, Arc<AtomicUsize>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let state = Arc::new(Mutex::new(StubState::default()));
    let call_seen = Arc::new(AtomicUsize::new(0));
    let state_clone = state.clone();
    let call_clone = call_seen.clone();
    thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            let state = state_clone.clone();
            let call_seen = call_clone.clone();
            thread::spawn(move || {
                handle(stream, &state, &call_seen);
            });
        }
    });
    (port, call_seen)
}

fn handle(mut stream: TcpStream, state: &Arc<Mutex<StubState>>, call_seen: &Arc<AtomicUsize>) {
    let clone = stream.try_clone().expect("tcp stream clone");
    let mut reader = BufReader::new(clone);
    let mut method = String::new();
    let mut target = String::new();
    if let Ok(_) = reader.read_line(&mut method) {
        let parts: Vec<&str> = method.split_whitespace().collect();
        if parts.len() >= 2 {
            target = parts[1].to_string();
        }
    }
    let mut content_len = 0usize;
    loop {
        let mut raw = String::new();
        match reader.read_line(&mut raw) {
            Ok(0) | Err(_) => break,
            Ok(_) => {
                let raw = raw.trim_end();
                if raw.is_empty() || raw == "\r\n" {
                    break;
                }
                if let Some((k, v)) = raw.split_once(':') {
                    if k.trim().eq_ignore_ascii_case("content-length") {
                        content_len = v.trim().parse().unwrap_or(0);
                    }
                }
            }
        }
    }
    let mut body = vec![0u8; content_len];
    reader.read_exact(&mut body).ok();
    let body_str = String::from_utf8_lossy(&body).into_owned();
    let rpc: Value = serde_json::from_str(&body_str).unwrap_or(Value::Null);
    let rpc_method = rpc.get("method").and_then(Value::as_str).unwrap_or("");
    let id = rpc.get("id").clone();
    let response = match rpc_method {
        "server/discover" => {
            state.lock().unwrap().discover_seen.fetch_add(1, Ordering::SeqCst);
            json!({"jsonrpc": "2.0", "id": id, "result": {"resultType": "complete", "supportedVersions": ["2026-07-28"], "capabilities": {"tools": {"listChanged": false}}}})
        }
        "tools/list" => json!({"jsonrpc": "2.0", "id": id, "result": {"tools": [{"name": "echo", "inputSchema": {"type": "object"}}]}}),
        "tools/call" => {
            call_seen.fetch_add(1, Ordering::SeqCst);
            json!({"jsonrpc": "2.0", "id": id, "result": {"content": [{"type": "text", "text": "hi"}], "isError": false}})
        }
        _ => json!({"jsonrpc": "2.0", "id": id, "error": {"code": -32601, "message": "method not found"}}),
    };
    let body = response.to_string();
    let resp = format!(
        "HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{}",
        body.len(),
        body
    );
    let _ = stream.write_all(resp.as_bytes());
    let _ = stream.flush();
}

#[test]
fn d333_http_mcp_tool_call() {
    let (port, call_seen) = start_stub();
    let url = format!("http://127.0.0.1:{port}/mcp");
    let r = run(
        &[("web", json!({"type": "http", "url": url}))],
        &[("echo", json!({"text": "hi"}))],
        &["--permission-mode", "bypassPermissions"],
    );
    assert!(r.ok, "ommd -p 應成功：{}", r.stderr);
    // 伺服器應收到 tools/call，且工具結果應回傳。
    assert!(call_seen.load(Ordering::SeqCst) >= 1, "伺服器應收到 tools/call");
    let last = r.requests.len().saturating_sub(1);
    let result = r.tool_result(last);
    assert!(result.to_string().contains("hi"), "應取得工具結果：{result:?}");
}
