//! SA-359（REQ-319 第一批）：HTTP 傳輸對本機 stub 伺服器（127.0.0.1、隨機埠）。
//! 每個測試記錄 stub 收到的請求；不連外部網路，不讀取環境變數。

use oh_my_moda_config::mcp::McpConfig;
use oh_my_moda_mcp::{McpClient, McpTimeouts};
use serde_json::{json, Value};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

#[derive(Clone, Debug)]
struct Req {
    target: String,
    headers: Vec<(String, String)>,
    body: String,
}

impl Req {
    fn header(&self, name: &str) -> Option<&str> {
        self.headers.iter().find(|(k, _)| k.eq_ignore_ascii_case(name)).map(|(_, v)| v.as_str())
    }
    fn rpc(&self) -> Value {
        serde_json::from_str(&self.body).unwrap_or(Value::Null)
    }
    /// JSON-RPC `method`；客戶端的回覆（無 method）為空字串。
    fn rpc_method(&self) -> String {
        self.rpc()["method"].as_str().unwrap_or_default().to_string()
    }
}

struct Resp {
    status: u16,
    content_type: String,
    body: Vec<u8>,
    extra: Vec<(String, String)>,
}

impl Resp {
    fn new(status: u16, content_type: &str, body: impl Into<Vec<u8>>) -> Self {
        Self { status, content_type: content_type.to_string(), body: body.into(), extra: Vec::new() }
    }
    fn json(v: Value) -> Self {
        Self::new(200, "application/json", v.to_string())
    }
    fn with(mut self, name: &str, value: &str) -> Self {
        self.extra.push((name.to_string(), value.to_string()));
        self
    }
}

struct Stub {
    port: u16,
    seen: Arc<Mutex<Vec<Req>>>,
}

impl Stub {
    fn start(handler: impl Fn(&Req) -> Resp + Send + Sync + 'static) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let seen = Arc::new(Mutex::new(Vec::new()));
        let sink = seen.clone();
        let handler: Arc<dyn Fn(&Req) -> Resp + Send + Sync> = Arc::new(handler);
        std::thread::spawn(move || {
            for stream in listener.incoming().flatten() {
                let (sink, handler) = (sink.clone(), handler.clone());
                std::thread::spawn(move || serve(stream, &sink, &handler));
            }
        });
        Self { port, seen }
    }

    fn url(&self, path: &str) -> String {
        format!("http://127.0.0.1:{}{path}", self.port)
    }

    fn seen(&self) -> Vec<Req> {
        self.seen.lock().unwrap().clone()
    }

    fn methods(&self) -> Vec<String> {
        self.seen().iter().map(Req::rpc_method).collect()
    }

    fn count(&self, method: &str) -> usize {
        self.seen().iter().filter(|r| r.rpc_method() == method).count()
    }
}

fn serve(mut stream: TcpStream, sink: &Mutex<Vec<Req>>, handler: &Arc<dyn Fn(&Req) -> Resp + Send + Sync>) {
    let Some(req) = read_req(&stream) else { return };
    sink.lock().unwrap().push(req.clone());
    let resp = (**handler)(&req);
    let mut head = format!(
        "HTTP/1.1 {} STUB\r\ncontent-type: {}\r\ncontent-length: {}\r\nconnection: close\r\n",
        resp.status,
        resp.content_type,
        resp.body.len()
    );
    for (name, value) in &resp.extra {
        head.push_str(&format!("{name}: {value}\r\n"));
    }
    head.push_str("\r\n");
    let _ = stream.write_all(head.as_bytes());
    let _ = stream.write_all(&resp.body);
}

fn read_req(stream: &TcpStream) -> Option<Req> {
    let mut reader = BufReader::new(stream.try_clone().ok()?);
    let mut line = String::new();
    reader.read_line(&mut line).ok()?;
    let target = line.split_whitespace().nth(1)?.to_string();
    let mut headers = Vec::new();
    let mut len = 0;
    loop {
        let mut raw = String::new();
        reader.read_line(&mut raw).ok()?;
        let raw = raw.trim_end();
        if raw.is_empty() {
            break;
        }
        if let Some((k, v)) = raw.split_once(':') {
            let (k, v) = (k.trim().to_string(), v.trim().to_string());
            if k.eq_ignore_ascii_case("content-length") {
                len = v.parse().unwrap_or(0);
            }
            headers.push((k, v));
        }
    }
    let mut body = vec![0u8; len];
    reader.read_exact(&mut body).ok()?;
    Some(Req { target, headers, body: String::from_utf8_lossy(&body).into_owned() })
}

/// 一般的 MCP 伺服器：初始化回 2025-11-25 與 session，工具呼叫回 "hi"。
fn mcp(req: &Req) -> Resp {
    let id = req.rpc()["id"].clone();
    match req.rpc_method().as_str() {
        "initialize" => Resp::json(json!({"jsonrpc": "2.0", "id": id, "result": {
            "protocolVersion": "2025-11-25", "capabilities": {"tools": {}}, "serverInfo": {"name": "stub", "version": "1"}
        }}))
        .with("Mcp-Session-Id", "sess-1"),
        "tools/list" => Resp::json(json!({"jsonrpc": "2.0", "id": id, "result": {"tools": [{"name": "echo", "inputSchema": {"type": "object"}}]}})),
        "tools/call" => Resp::json(json!({"jsonrpc": "2.0", "id": id, "result": {"content": [{"type": "text", "text": "hi"}], "isError": false}})),
        m if m.starts_with("notifications/") || m.is_empty() => Resp::new(202, "text/plain", ""),
        _ => Resp::json(json!({"jsonrpc": "2.0", "id": id, "error": {"code": -32601, "message": "nope"}})),
    }
}

/// 同 [`mcp`]，但 `initialize` 回傳指定的協定版本。
fn server_with_version(version: &'static str) -> impl Fn(&Req) -> Resp + Send + Sync + 'static {
    move |req: &Req| {
        if req.rpc_method() == "initialize" {
            let id = req.rpc()["id"].clone();
            return Resp::json(json!({"jsonrpc": "2.0", "id": id, "result": {"protocolVersion": version, "capabilities": {}}}))
                .with("Mcp-Session-Id", "sess-1");
        }
        mcp(req)
    }
}

async fn connect_to(entry: Value) -> anyhow::Result<McpClient> {
    let config = McpConfig::from_str(&json!({"mcpServers": {"web": entry}}).to_string()).unwrap();
    let server = config.server("web").unwrap();
    let timeouts = McpTimeouts { startup: Duration::from_secs(10), request: Duration::from_secs(10) };
    McpClient::connect("web", server, timeouts, None).await
}

#[tokio::test]
async fn json_response_uses_the_c1_order_and_c2_headers() {
    let stub = Stub::start(mcp);
    let client = connect_to(json!({"type": "http", "url": stub.url("/mcp")})).await.unwrap();
    let out = client.call_tool("echo", json!({})).await.unwrap();
    assert_eq!(out["content"][0]["text"], "hi");
    assert_eq!(stub.methods(), ["initialize", "notifications/initialized", "tools/call"]);
    let seen = stub.seen();
    let call = &seen[2];
    assert_eq!(call.header("MCP-Protocol-Version"), Some("2025-11-25"));
    assert_eq!(call.header("Mcp-Session-Id"), Some("sess-1"));
    assert!(call.header("Accept").unwrap_or_default().contains("text/event-stream"));
}

#[tokio::test]
async fn sse_response_answers_server_requests_and_returns_the_result() {
    let stub = Stub::start(|req: &Req| {
        if req.rpc_method() != "tools/call" {
            return mcp(req);
        }
        let id = req.rpc()["id"].clone();
        let sse = format!(
            "data: {{\"jsonrpc\":\"2.0\",\"id\":\"p1\",\"method\":\"ping\"}}\r\n\r\n\
             data: {{\"jsonrpc\":\"2.0\",\"id\":\"r1\",\"method\":\"roots/list\"}}\r\n\r\n\
             : keep-alive\r\n\
             data: {{\"jsonrpc\":\"2.0\",\"id\":{id},\"result\":{{\"content\":[{{\"type\":\"text\",\"text\":\"sse\"}}]}}}}\r\n\r\n"
        );
        Resp::new(200, "Text/Event-Stream; charset=utf-8", sse)
    });
    let client = connect_to(json!({"type": "http", "url": stub.url("/mcp")})).await.unwrap();
    let out = client.call_tool("echo", json!({})).await.unwrap();
    assert_eq!(out["content"][0]["text"], "sse");
    let replies: Vec<Value> = stub.seen().iter().map(Req::rpc).filter(|v| v["id"] == "p1" || v["id"] == "r1").collect();
    assert_eq!(replies.len(), 2, "{replies:?}");
    assert_eq!(replies.iter().find(|v| v["id"] == "p1").unwrap()["result"], json!({}));
    let roots = replies.iter().find(|v| v["id"] == "r1").unwrap();
    assert!(roots["result"]["roots"][0]["uri"].as_str().unwrap_or_default().starts_with("file://"));
}

#[tokio::test]
async fn negotiated_version_is_used_later_and_unknown_versions_fail() {
    let stub = Stub::start(server_with_version("1999-01-01"));
    let err = connect_to(json!({"type": "http", "url": stub.url("/mcp")})).await.err().unwrap();
    assert!(format!("{err:#}").contains("1999-01-01"), "{err:#}");

    let stub = Stub::start(server_with_version("2025-03-26"));
    let client = connect_to(json!({"type": "http", "url": stub.url("/mcp")})).await.unwrap();
    client.call_tool("echo", json!({})).await.unwrap();
    assert_eq!(stub.seen()[2].header("MCP-Protocol-Version"), Some("2025-03-26"));
}

#[tokio::test]
async fn html_answer_is_refused_with_its_content_type() {
    let stub = Stub::start(|req: &Req| {
        if req.rpc_method() == "initialize" {
            return Resp::new(200, "text/html", "<html>login</html>");
        }
        mcp(req)
    });
    let err = connect_to(json!({"type": "http", "url": stub.url("/mcp")})).await.err().unwrap();
    assert!(format!("{err:#}").contains("text/html"), "{err:#}");
}

#[tokio::test]
async fn expired_session_reinitializes_and_retries_once() {
    let calls = Arc::new(AtomicUsize::new(0));
    let c = calls.clone();
    let stub = Stub::start(move |req: &Req| {
        if req.rpc_method() == "tools/call" && c.fetch_add(1, Ordering::SeqCst) == 0 {
            return Resp::new(404, "text/plain", "gone");
        }
        mcp(req)
    });
    let client = connect_to(json!({"type": "http", "url": stub.url("/mcp")})).await.unwrap();
    assert_eq!(client.call_tool("echo", json!({})).await.unwrap()["content"][0]["text"], "hi");
    assert_eq!(stub.count("initialize"), 2);
    assert_eq!(stub.count("tools/call"), 2);
}

#[tokio::test]
async fn second_404_after_reinit_is_an_error_without_another_retry() {
    let stub = Stub::start(|req: &Req| {
        if req.rpc_method() == "tools/call" {
            return Resp::new(404, "text/plain", "gone");
        }
        mcp(req)
    });
    let client = connect_to(json!({"type": "http", "url": stub.url("/mcp")})).await.unwrap();
    let err = client.call_tool("echo", json!({})).await.err().unwrap();
    assert!(format!("{err:#}").contains("session expired"), "{err:#}");
    assert_eq!(stub.count("tools/call"), 2);
    assert_eq!(stub.count("initialize"), 2);
}

#[tokio::test]
async fn server_error_on_tool_call_is_not_retried() {
    let stub = Stub::start(|req: &Req| {
        if req.rpc_method() == "tools/call" {
            return Resp::new(500, "text/plain", "boom");
        }
        mcp(req)
    });
    let client = connect_to(json!({"type": "http", "url": stub.url("/mcp")})).await.unwrap();
    let msg = format!("{:#}", client.call_tool("echo", json!({})).await.err().unwrap());
    assert!(msg.contains("500") && msg.contains("boom"), "{msg}");
    assert_eq!(stub.count("tools/call"), 1);
}

#[tokio::test]
async fn cross_origin_redirect_is_refused_and_the_target_sees_nothing() {
    let target = Stub::start(mcp);
    let target_url = target.url("/mcp");
    let stub = Stub::start(move |req: &Req| {
        if req.rpc_method() == "tools/call" {
            return Resp::new(307, "text/plain", "").with("Location", &target_url);
        }
        mcp(req)
    });
    let client = connect_to(json!({"type": "http", "url": stub.url("/mcp"), "headers": {"X-Api-Key": "k-1"}})).await.unwrap();
    let msg = format!("{:#}", client.call_tool("echo", json!({})).await.err().unwrap());
    assert!(msg.contains(&format!("http://127.0.0.1:{}", target.port)) && !msg.contains("/mcp"), "{msg}");
    assert!(target.seen().is_empty(), "{:?}", target.seen());
}

#[tokio::test]
async fn oversized_response_fails_the_call_and_the_connection_survives() {
    let calls = Arc::new(AtomicUsize::new(0));
    let c = calls.clone();
    let stub = Stub::start(move |req: &Req| {
        if req.rpc_method() == "tools/call" && c.fetch_add(1, Ordering::SeqCst) == 0 {
            let pad = "a".repeat(17 * 1024 * 1024);
            return Resp::json(json!({"jsonrpc": "2.0", "id": req.rpc()["id"], "result": {"pad": pad}}));
        }
        mcp(req)
    });
    let client = connect_to(json!({"type": "http", "url": stub.url("/mcp")})).await.unwrap();
    let msg = format!("{:#}", client.call_tool("echo", json!({})).await.err().unwrap());
    assert!(msg.contains("larger than 16 MB"), "{msg}");
    assert_eq!(client.call_tool("echo", json!({})).await.unwrap()["content"][0]["text"], "hi");
}

#[tokio::test]
async fn configured_header_values_never_reach_the_error_text() {
    let stub = Stub::start(|req: &Req| {
        if req.rpc_method() == "tools/call" {
            let echoed = req.header("Authorization").unwrap_or_default();
            return Resp::new(500, "text/plain", format!("you sent {echoed}"));
        }
        mcp(req)
    });
    let client = connect_to(json!({"type": "http", "url": stub.url("/mcp"), "headers": {"Authorization": "Bearer FAKE-SECRET"}}))
        .await
        .unwrap();
    let msg = format!("{:#}", client.call_tool("echo", json!({})).await.err().unwrap());
    assert!(!msg.contains("FAKE-SECRET") && msg.contains("<redacted>"), "{msg}");
}

#[tokio::test]
async fn unauthorized_without_configured_header_asks_for_headers_not_login() {
    let stub = Stub::start(|_: &Req| Resp::new(401, "text/plain", "no"));
    let err = connect_to(json!({"type": "http", "url": stub.url("/mcp")})).await.err().unwrap();
    let msg = format!("{err:#}");
    assert!(msg.contains("needs you to sign in") && msg.contains("'headers'") && !msg.contains("mcp login"), "{msg}");
}

#[tokio::test]
async fn non_http_scheme_is_refused_before_connecting() {
    let err = connect_to(json!({"type": "http", "url": "ftp://127.0.0.1:9/mcp"})).await.err().unwrap();
    assert!(format!("{err:#}").contains("not an http or https address"), "{err:#}");
}

#[tokio::test]
async fn sse_type_keeps_the_explicit_not_supported_message() {
    let err = connect_to(json!({"type": "sse", "url": "http://127.0.0.1:9/sse"})).await.err().unwrap();
    assert!(format!("{err:#}").contains("SSE MCP transport not yet supported"), "{err:#}");
}
