//! SA-359 批次 1b（REQ-319 FR-319-09、AC-319-09）：工具呼叫總時間、閒置上限、取消通知。
//! 使用 `sa359_mcp_http` 的本機 stub；另有原始 TCP 伺服器用來模擬「只送標頭」與「每秒送進度」。

use super::sa359_mcp_http::{mcp, read_req, Req, Resp, Stub};
use oh_my_moda_config::mcp::McpConfig;
use oh_my_moda_mcp::{McpClient, McpTimeouts};
use serde_json::{json, Value};
use std::future::Future;
use std::io::Write;
use std::net::{TcpListener, TcpStream};
use std::sync::Arc;
use std::time::{Duration, Instant};

fn limits(request_ms: u64, idle_ms: Option<u64>) -> McpTimeouts {
    McpTimeouts {
        startup: Duration::from_secs(10),
        request: Duration::from_millis(request_ms),
        tool_call: Duration::from_millis(request_ms),
        idle: idle_ms.map(Duration::from_millis),
        stdio_idle: None,
        ..McpTimeouts::default()
    }
}

async fn connect_timed(entry: Value, timeouts: McpTimeouts) -> McpClient {
    let config = McpConfig::from_str(&json!({"mcpServers": {"web": entry}}).to_string()).unwrap();
    McpClient::connect("web", config.server("web").unwrap(), timeouts, None).await.unwrap()
}

/// `tools/call` 前的 `initialize` 與通知照常回應；`tools/call` 先等 `secs` 秒才回。
fn slow_call(secs: u64) -> impl Fn(&Req) -> Resp + Send + Sync + 'static {
    move |req: &Req| {
        if req.rpc_method() == "tools/call" {
            std::thread::sleep(Duration::from_secs(secs));
        }
        mcp(req)
    }
}

/// 取消通知在背景送出，最多等 3 秒。
async fn wait_for(stub: &Stub, method: &str) -> Option<Req> {
    let deadline = Instant::now() + Duration::from_secs(3);
    loop {
        if let Some(req) = stub.seen().into_iter().find(|r| r.rpc_method() == method) {
            return Some(req);
        }
        if Instant::now() >= deadline {
            return None;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
}

/// 原始 TCP 伺服器：`initialize` 與通知照常回應；`tools/call` 交給 `call`，由它自行寫出標頭與內容。
fn raw_server(call: impl Fn(&Req, &mut TcpStream) + Send + Sync + 'static) -> u16 {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let call = Arc::new(call);
    std::thread::spawn(move || {
        for mut stream in listener.incoming().flatten() {
            let call = call.clone();
            std::thread::spawn(move || {
                let Some(req) = read_req(&stream) else { return };
                if req.rpc_method() == "tools/call" {
                    return call(&req, &mut stream);
                }
                let body = if req.rpc_method() == "initialize" {
                    json!({"jsonrpc": "2.0", "id": req.rpc()["id"], "result": {"protocolVersion": "2025-11-25", "capabilities": {}}})
                        .to_string()
                } else {
                    String::new()
                };
                let status = if body.is_empty() { "202 Accepted" } else { "200 OK" };
                let _ = write!(
                    stream,
                    "HTTP/1.1 {status}\r\ncontent-type: application/json\r\nmcp-session-id: sess-1\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}",
                    body.len()
                );
            });
        }
    });
    port
}

async fn call_err(client: &McpClient) -> String {
    client.call_tool("echo", json!({})).await.unwrap_err().to_string()
}

#[tokio::test]
async fn server_timeout_aborts_sends_one_cancel_and_says_outcome_unknown() {
    let stub = Stub::start(slow_call(30));
    let client = connect_timed(json!({"type": "http", "url": stub.url("/mcp"), "timeout": 2000}), limits(3000, None)).await;
    let started = Instant::now();
    let err = call_err(&client).await;
    assert!(started.elapsed() < Duration::from_millis(3500), "{:?}", started.elapsed());
    assert!(err.contains("timed out after 2000 ms") && err.contains("the server's 'timeout' setting"), "{err}");
    assert!(err.contains("outcome is unknown"), "{err}");
    let call = stub.seen().into_iter().find(|r| r.rpc_method() == "tools/call").unwrap();
    let cancel = wait_for(&stub, "notifications/cancelled").await.expect("取消通知未送出");
    assert_eq!(cancel.rpc()["params"]["requestId"], call.rpc()["id"]);
    assert_eq!(stub.count("tools/call"), 1, "tools/call 不得重送");
    assert_eq!(stub.count("notifications/cancelled"), 1);
}

#[tokio::test]
async fn env_tool_timeout_applies_without_server_timeout() {
    let stub = Stub::start(slow_call(30));
    let client = connect_timed(json!({"type": "http", "url": stub.url("/mcp")}), limits(3000, None)).await;
    let err = call_err(&client).await;
    assert!(err.contains("timed out after 3000 ms") && err.contains("MCP_TOOL_TIMEOUT"), "{err}");
    assert!(wait_for(&stub, "notifications/cancelled").await.is_some());
}

#[tokio::test]
async fn idle_limit_aborts_when_no_response_arrives() {
    let stub = Stub::start(slow_call(30));
    let client = connect_timed(json!({"type": "http", "url": stub.url("/mcp")}), limits(600_000, Some(3000))).await;
    let started = Instant::now();
    let err = call_err(&client).await;
    assert!(started.elapsed() < Duration::from_millis(4000), "{:?}", started.elapsed());
    assert!(err.contains("sent no response or progress for 3000 ms"), "{err}");
    assert!(err.contains("CLAUDE_CODE_MCP_TOOL_IDLE_TIMEOUT"), "{err}");
    assert!(err.contains("outcome is unknown"), "{err}");
    assert!(wait_for(&stub, "notifications/cancelled").await.is_some(), "閒置逾時也要取消");
}

#[tokio::test]
async fn idle_limit_aborts_when_headers_arrive_but_no_content() {
    let port = raw_server(|_req, stream| {
        let _ = stream.write_all(b"HTTP/1.1 200 OK\r\ncontent-type: text/event-stream\r\n\r\n");
        std::thread::sleep(Duration::from_secs(30));
    });
    let client = connect_timed(json!({"type": "http", "url": format!("http://127.0.0.1:{port}/mcp")}), limits(600_000, Some(3000))).await;
    let started = Instant::now();
    let err = call_err(&client).await;
    assert!(started.elapsed() < Duration::from_millis(4000), "{:?}", started.elapsed());
    assert!(err.contains("sent no response or progress for 3000 ms"), "{err}");
}

#[tokio::test]
async fn progress_notifications_keep_a_call_alive_past_the_idle_limit() {
    let port = raw_server(|req, stream| {
        let id = req.rpc()["id"].clone();
        let _ = stream.write_all(b"HTTP/1.1 200 OK\r\ncontent-type: text/event-stream\r\n\r\n");
        for _ in 0..6 {
            std::thread::sleep(Duration::from_secs(1));
            let _ = stream.write_all(b": keep-alive\n\n");
        }
        let result = json!({"jsonrpc": "2.0", "id": id, "result": {"content": [{"type": "text", "text": "done"}], "isError": false}});
        let _ = stream.write_all(format!("data: {result}\n\n").as_bytes());
    });
    let client = connect_timed(json!({"type": "http", "url": format!("http://127.0.0.1:{port}/mcp")}), limits(600_000, Some(3000))).await;
    let out = client.call_tool("echo", json!({})).await.expect("每秒有進度，不應逾時");
    assert_eq!(out["content"][0]["text"], "done");
}

#[tokio::test]
async fn header_wait_is_bounded_only_by_the_idle_limit() {
    // 標頭等待 2 秒、閒置上限 3 秒：成功。程式沒有固定 60 秒的標頭上限（OQ-10）。
    let stub = Stub::start(slow_call(2));
    let client = connect_timed(json!({"type": "http", "url": stub.url("/mcp")}), limits(600_000, Some(3000))).await;
    let out = client.call_tool("echo", json!({})).await.unwrap();
    assert_eq!(out["content"][0]["text"], "hi");
    assert_eq!(stub.count("notifications/cancelled"), 0);
}

#[tokio::test]
async fn dropping_an_in_flight_call_sends_a_cancel() {
    let stub = Stub::start(slow_call(30));
    let client = connect_timed(json!({"type": "http", "url": stub.url("/mcp")}), limits(600_000, None)).await;
    let _ = tokio::time::timeout(Duration::from_millis(500), client.call_tool("echo", json!({}))).await;
    assert!(wait_for(&stub, "notifications/cancelled").await.is_some(), "future 被丟棄時要取消");
}

#[tokio::test]
async fn completed_calls_send_no_cancel() {
    let stub = Stub::start(mcp);
    let client = connect_timed(json!({"type": "http", "url": stub.url("/mcp")}), limits(10_000, Some(5_000))).await;
    client.call_tool("echo", json!({})).await.unwrap();
    client.call_tool("echo", json!({})).await.unwrap();
    assert_eq!(stub.count("tools/call"), 2);
    assert_eq!(stub.count("notifications/cancelled"), 0);
}

#[tokio::test]
async fn shutdown_during_a_call_sends_no_cancel() {
    let stub = Stub::start(slow_call(30));
    let client = Arc::new(connect_timed(json!({"type": "http", "url": stub.url("/mcp")}), limits(600_000, None)).await);
    let call = {
        let client = client.clone();
        tokio::spawn(async move { client.call_tool("echo", json!({})).await.unwrap_err().to_string() })
    };
    tokio::time::sleep(Duration::from_millis(300)).await;
    client.shutdown().await;
    let err = call.await.unwrap();
    assert!(err.contains("shut down"), "{err}");
    tokio::time::sleep(Duration::from_millis(500)).await;
    assert_eq!(stub.count("notifications/cancelled"), 0, "shutdown 造成的中止不送取消");
}

#[test]
fn server_timeout_must_be_a_whole_number_of_at_least_1000_ms() {
    for (value, expect) in [(json!(2000), Some(2000)), (json!(999), None), (json!(0), None), (json!("2000"), None), (json!(2.5), None)] {
        let config = McpConfig::from_str(&json!({"mcpServers": {"web": {"url": "http://127.0.0.1:1/mcp", "timeout": value}}}).to_string());
        let config = config.expect("無效的 timeout 不得讓設定解析失敗");
        assert_eq!(config.server("web").unwrap().tool_timeout(), expect.map(Duration::from_millis), "{value}");
    }
}

#[test]
fn idle_limit_is_read_from_the_environment() {
    let idle = |v: Option<&str>| McpTimeouts::from_lookup(|k| (k == "CLAUDE_CODE_MCP_TOOL_IDLE_TIMEOUT").then(|| v.unwrap().to_string())).idle;
    assert_eq!(idle(Some("0")), None);
    assert_eq!(idle(Some("500")), Some(Duration::from_millis(1000)));
    assert_eq!(idle(Some("4000")), Some(Duration::from_millis(4000)));
    assert_eq!(idle(Some("abc")), Some(Duration::from_secs(300)));
    assert_eq!(McpTimeouts::from_lookup(|_| None).idle, Some(Duration::from_secs(300)));
}

/// 伺服器 `timeout`（5 秒）比閒置上限（1 秒）長：閒置上限改用 `timeout`，2 秒後才回應仍成功（FR-319-09）。
#[tokio::test]
async fn idle_limit_is_raised_to_a_longer_server_timeout() {
    let stub = Stub::start(slow_call(2));
    let client = connect_timed(json!({"type": "http", "url": stub.url("/mcp"), "timeout": 5000}), limits(600_000, Some(1000))).await;
    let out = client.call_tool("echo", json!({})).await.expect("閒置上限應改用 timeout 的 5 秒");
    assert_eq!(out["content"][0]["text"], "hi");
}

/// 呼叫已開始、shutdown 之後直接丟棄（不再輪詢）：不送取消（NFR-319-04）。
#[tokio::test]
async fn shutdown_then_drop_of_a_started_call_sends_no_cancel() {
    let stub = Stub::start(slow_call(30));
    let client = connect_timed(json!({"type": "http", "url": stub.url("/mcp")}), limits(600_000, None)).await;
    let mut call = Box::pin(client.call_tool("echo", json!({})));
    // 只輪詢一次：請求已送出並註冊 shutdown 的喚醒。
    std::future::poll_fn(|cx| {
        let _ = call.as_mut().poll(cx);
        std::task::Poll::Ready(())
    })
    .await;
    client.shutdown().await;
    drop(call);
    tokio::time::sleep(Duration::from_millis(500)).await;
    assert_eq!(stub.count("notifications/cancelled"), 0, "shutdown 後丟棄不得送取消");
}

/// stdio 的工具逾時也要說明結果不明，並寫出 `timeout` 設定為來源（FR-319-10、裁決 3）。
#[tokio::test]
async fn stdio_tool_timeout_names_the_outcome_and_the_server_setting() {
    const FAKE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/fake_mcp_server.py");
    let entry = json!({"command": "python3", "args": ["-I", FAKE, "normal"], "timeout": 1000});
    let client = connect_timed(entry, limits(600_000, None)).await;
    let started = Instant::now();
    let err = client.call_tool("sleep", json!({})).await.unwrap_err().to_string();
    assert!(started.elapsed() < Duration::from_millis(3000), "{:?}", started.elapsed());
    assert!(err.contains("timed out after 1000 ms") && err.contains("the server's 'timeout' setting"), "{err}");
    assert!(err.contains("outcome is unknown"), "{err}");
}

/// SA-420：沒有設定總時限時由閒置上限中止。
#[tokio::test]
async fn default_total_limit_leaves_the_idle_limit_in_charge() {
    let stub = Stub::start(slow_call(30));
    let timeouts = McpTimeouts { idle: Some(Duration::from_secs(1)), ..McpTimeouts::default() };
    let client = connect_timed(json!({"type": "http", "url": stub.url("/mcp")}), timeouts).await;
    let err = call_err(&client).await;
    assert!(err.contains("sent no response or progress for 1000 ms"), "{err}");
}
