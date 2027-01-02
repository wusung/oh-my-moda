//! SA-359（REQ-319 第一批）：HTTP 傳輸對本機 stub 伺服器（127.0.0.1、隨機埠）。
//! 每個測試記錄 stub 收到的請求；不連外部網路，不讀取環境變數。

use oh_my_moda_config::mcp::McpConfig;
use oh_my_moda_mcp::{McpClient, McpTimeouts};
use serde_json::{json, Value};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Barrier, Mutex};
use std::time::Duration;

#[derive(Clone, Debug)]
pub(super) struct Req {
    target: String,
    headers: Vec<(String, String)>,
    body: String,
}

impl Req {
    pub(super) fn header(&self, name: &str) -> Option<&str> {
        self.headers.iter().find(|(k, _)| k.eq_ignore_ascii_case(name)).map(|(_, v)| v.as_str())
    }
    pub(super) fn rpc(&self) -> Value {
        serde_json::from_str(&self.body).unwrap_or(Value::Null)
    }
    /// JSON-RPC `method`；客戶端的回覆（無 method）為空字串。
    pub(super) fn rpc_method(&self) -> String {
        self.rpc()["method"].as_str().unwrap_or_default().to_string()
    }
}

pub(super) struct Resp {
    status: u16,
    content_type: String,
    body: Vec<u8>,
    extra: Vec<(String, String)>,
    /// true：不寫任何回應就關閉連線（回應標頭之前斷線）。
    close: bool,
}

impl Resp {
    pub(super) fn new(status: u16, content_type: &str, body: impl Into<Vec<u8>>) -> Self {
        Self { status, content_type: content_type.to_string(), body: body.into(), extra: Vec::new(), close: false }
    }
    pub(super) fn close() -> Self {
        Self { close: true, ..Self::new(200, "text/plain", "") }
    }
    pub(super) fn json(v: Value) -> Self {
        Self::new(200, "application/json", v.to_string())
    }
    pub(super) fn with(mut self, name: &str, value: &str) -> Self {
        self.extra.push((name.to_string(), value.to_string()));
        self
    }
}

pub(super) struct Stub {
    port: u16,
    seen: Arc<Mutex<Vec<Req>>>,
}

impl Stub {
    pub(super) fn start(handler: impl Fn(&Req) -> Resp + Send + Sync + 'static) -> Self {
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

    pub(super) fn url(&self, path: &str) -> String {
        format!("http://127.0.0.1:{}{path}", self.port)
    }

    pub(super) fn seen(&self) -> Vec<Req> {
        self.seen.lock().unwrap().clone()
    }

    pub(super) fn methods(&self) -> Vec<String> {
        self.seen().iter().map(Req::rpc_method).collect()
    }

    pub(super) fn count(&self, method: &str) -> usize {
        self.seen().iter().filter(|r| r.rpc_method() == method).count()
    }
}

pub(super) fn serve(mut stream: TcpStream, sink: &Mutex<Vec<Req>>, handler: &Arc<dyn Fn(&Req) -> Resp + Send + Sync>) {
    let Some(req) = read_req(&stream) else { return };
    sink.lock().unwrap().push(req.clone());
    let resp = (**handler)(&req);
    if resp.close {
        return;
    }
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

pub(super) fn read_req(stream: &TcpStream) -> Option<Req> {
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
pub(super) fn mcp(req: &Req) -> Resp {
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
pub(super) fn server_with_version(version: &'static str) -> impl Fn(&Req) -> Resp + Send + Sync + 'static {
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
    let timeouts = McpTimeouts { startup: Duration::from_secs(10), request: Duration::from_secs(10), tool_call: Duration::from_secs(10), ..McpTimeouts::default() };
    McpClient::connect("web", server, timeouts, None).await
}

#[tokio::test]
async fn json_response_uses_the_c1_order_and_c2_headers() {
    let stub = Stub::start(mcp);
    let client = connect_to(json!({"type": "http", "url": stub.url("/mcp")})).await.unwrap();
    let out = client.call_tool("echo", json!({})).await.unwrap();
    assert_eq!(out["content"][0]["text"], "hi");
    assert_eq!(stub.methods(), ["server/discover", "initialize", "notifications/initialized", "tools/call"]);
    let seen = stub.seen();
    let call = &seen[3];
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
    // 回覆在背景送出，等它們到達。
    for _ in 0..100 {
        if stub.seen().iter().filter(|r| r.rpc()["id"] == "p1" || r.rpc()["id"] == "r1").count() == 2 {
            break;
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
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
    assert_eq!(stub.seen()[3].header("MCP-Protocol-Version"), Some("2025-03-26"));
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
            let pad = "a".repeat(30 * 1024 * 1024);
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

/// `tools/call` 的回應：先 `ping`（伺服器請求），再結果。
fn ping_then_result(req: &Req) -> Resp {
    let id = req.rpc()["id"].clone();
    let sse = format!(
        "data: {{\"jsonrpc\":\"2.0\",\"id\":\"p1\",\"method\":\"ping\"}}\r\n\r\n\
         data: {{\"jsonrpc\":\"2.0\",\"id\":{id},\"result\":{{\"content\":[{{\"type\":\"text\",\"text\":\"sse\"}}]}}}}\r\n\r\n"
    );
    Resp::new(200, "text/event-stream", sse)
}

/// 同一步 `tools/call` 收到後直接關閉連線：只能收到一次，且訊息說明結果不明。
#[tokio::test]
async fn tool_call_closed_before_headers_is_sent_once_and_says_outcome_unknown() {
    let stub = Stub::start(|req: &Req| if req.rpc_method() == "tools/call" { Resp::close() } else { mcp(req) });
    let client = connect_to(json!({"type": "http", "url": stub.url("/mcp")})).await.unwrap();
    let msg = format!("{:#}", client.call_tool("echo", json!({})).await.err().unwrap());
    assert!(msg.contains("The outcome is unknown"), "{msg}");
    assert_eq!(stub.count("tools/call"), 1);
}

#[tokio::test]
async fn closed_initialize_and_refused_connection_have_no_outcome_note() {
    let stub = Stub::start(|req: &Req| if req.rpc_method() == "initialize" { Resp::close() } else { mcp(req) });
    let err = connect_to(json!({"type": "http", "url": stub.url("/mcp")})).await.err().unwrap();
    assert!(!format!("{err:#}").contains("outcome is unknown"), "{err:#}");
    let err = connect_to(json!({"type": "http", "url": "http://127.0.0.1:9/mcp"})).await.err().unwrap();
    assert!(!format!("{err:#}").contains("outcome is unknown"), "{err:#}");
}

/// JSON 陣列：通知（tools/list_changed）、伺服器請求（ping）與回應都要處理。
#[tokio::test]
async fn json_batch_delivers_notifications_and_answers_server_requests() {
    let stub = Stub::start(|req: &Req| {
        if req.rpc_method() != "tools/call" {
            return mcp(req);
        }
        let id = req.rpc()["id"].clone();
        Resp::json(json!([
            {"jsonrpc": "2.0", "method": "notifications/tools/list_changed"},
            {"jsonrpc": "2.0", "id": "p9", "method": "ping"},
            {"jsonrpc": "2.0", "id": id, "result": {"content": [{"type": "text", "text": "batch"}]}}
        ]))
    });
    let client = connect_to(json!({"type": "http", "url": stub.url("/mcp")})).await.unwrap();
    let out = client.call_tool("echo", json!({})).await.unwrap();
    assert_eq!(out["content"][0]["text"], "batch");
    assert!(client.take_tools_changed(), "tools/list_changed 應被記下");
    for _ in 0..100 {
        if stub.seen().iter().any(|r| r.rpc()["id"] == "p9") {
            break;
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    assert!(stub.seen().iter().any(|r| r.rpc()["id"] == "p9" && r.rpc()["result"] == json!({})), "ping 的回覆未送出");
}

/// 伺服器不回應 ping 的回覆 POST：工具呼叫不能等它。
#[tokio::test]
async fn unanswered_server_request_reply_does_not_block_the_tool_call() {
    let stub = Stub::start(|req: &Req| {
        if req.rpc_method().is_empty() {
            std::thread::sleep(Duration::from_secs(5));
            return Resp::new(202, "text/plain", "");
        }
        if req.rpc_method() == "tools/call" {
            return ping_then_result(req);
        }
        mcp(req)
    });
    let client = connect_to(json!({"type": "http", "url": stub.url("/mcp")})).await.unwrap();
    let out = tokio::time::timeout(Duration::from_secs(2), client.call_tool("echo", json!({})))
        .await
        .expect("工具呼叫在 2 秒內應完成")
        .unwrap();
    assert_eq!(out["content"][0]["text"], "sse");
}

/// 兩個呼叫同時收到 404：只重新初始化一次。
#[tokio::test]
async fn concurrent_404s_reinitialize_once() {
    let gate = Arc::new(Barrier::new(2));
    let early = Arc::new(AtomicUsize::new(0));
    let (g, e) = (gate.clone(), early.clone());
    let stub = Stub::start(move |req: &Req| {
        if req.rpc_method() == "tools/call" && e.fetch_add(1, Ordering::SeqCst) < 2 {
            g.wait();
            return Resp::new(404, "text/plain", "gone");
        }
        mcp(req)
    });
    let client = connect_to(json!({"type": "http", "url": stub.url("/mcp")})).await.unwrap();
    let (a, b) = tokio::join!(client.call_tool("echo", json!({})), client.call_tool("echo", json!({})));
    assert_eq!(a.unwrap()["content"][0]["text"], "hi");
    assert_eq!(b.unwrap()["content"][0]["text"], "hi");
    assert_eq!(stub.count("initialize"), 2);
}

/// 500 本文含收到的 session id 與標頭中的 token：兩者都不得出現在錯誤文字。
#[tokio::test]
async fn session_id_and_configured_token_are_absent_from_error_text() {
    let stub = Stub::start(|req: &Req| {
        if req.rpc_method() == "tools/call" {
            let sid = req.header("Mcp-Session-Id").unwrap_or_default();
            let token = req.header("Authorization").unwrap_or_default();
            return Resp::new(500, "text/plain", format!("session {sid} token {token}"));
        }
        mcp(req)
    });
    let entry = json!({"type": "http", "url": stub.url("/mcp"), "headers": {"Authorization": "Bearer FAKE-SECRET"}});
    let client = connect_to(entry).await.unwrap();
    let msg = format!("{:#}", client.call_tool("echo", json!({})).await.err().unwrap());
    assert!(!msg.contains("sess-1") && !msg.contains("FAKE-SECRET") && msg.contains("<redacted>"), "{msg}");
}

/// 網址的帳密不得出現在連線前的錯誤。
#[tokio::test]
async fn url_credentials_are_masked_in_the_refusal() {
    let err = connect_to(json!({"type": "http", "url": "ftp://user:FAKE-PASS@127.0.0.1:9/mcp"})).await.err().unwrap();
    let msg = format!("{err:#}");
    assert!(!msg.contains("FAKE-PASS") && msg.contains("***@"), "{msg}");
}

/// JSON-RPC `code` 不是整數時不原樣顯示。
#[tokio::test]
async fn non_integer_rpc_code_is_not_shown_verbatim() {
    let stub = Stub::start(|req: &Req| {
        if req.rpc_method() == "tools/call" {
            let id = req.rpc()["id"].clone();
            return Resp::json(json!({"jsonrpc": "2.0", "id": id, "error": {"code": "<b>evil</b>", "message": "bad"}}));
        }
        mcp(req)
    });
    let client = connect_to(json!({"type": "http", "url": stub.url("/mcp")})).await.unwrap();
    let msg = format!("{:#}", client.call_tool("echo", json!({})).await.err().unwrap());
    assert!(msg.contains("(code ?)") && !msg.contains("evil"), "{msg}");
}

/// 429 與 503：只送一次；429 不加結果不明的說明，503 加上。
#[tokio::test]
async fn status_429_has_no_outcome_note_and_503_does() {
    for (code, note) in [(429u16, false), (503, true)] {
        let stub = Stub::start(move |req: &Req| {
            if req.rpc_method() == "tools/call" {
                return Resp::new(code, "text/plain", "busy");
            }
            mcp(req)
        });
        let client = connect_to(json!({"type": "http", "url": stub.url("/mcp")})).await.unwrap();
        let msg = format!("{:#}", client.call_tool("echo", json!({})).await.err().unwrap());
        assert_eq!(msg.contains("outcome is unknown"), note, "{code}: {msg}");
        assert_eq!(stub.count("tools/call"), 1, "{code}");
    }
}

/// AC-04：伺服器的 `sampling/createMessage` 回 -32601，工具結果仍成功。
#[tokio::test]
async fn sampling_request_gets_method_not_found() {
    let stub = Stub::start(|req: &Req| {
        if req.rpc_method() != "tools/call" {
            return mcp(req);
        }
        let id = req.rpc()["id"].clone();
        let sse = format!(
            "data: {{\"jsonrpc\":\"2.0\",\"id\":\"s1\",\"method\":\"sampling/createMessage\",\"params\":{{}}}}\r\n\r\n\
             data: {{\"jsonrpc\":\"2.0\",\"id\":{id},\"result\":{{\"content\":[{{\"type\":\"text\",\"text\":\"ok\"}}]}}}}\r\n\r\n"
        );
        Resp::new(200, "text/event-stream", sse)
    });
    let client = connect_to(json!({"type": "http", "url": stub.url("/mcp")})).await.unwrap();
    let out = client.call_tool("echo", json!({})).await.unwrap();
    assert_eq!(out["content"][0]["text"], "ok");
    for _ in 0..100 {
        if stub.seen().iter().any(|r| r.rpc()["id"] == "s1") {
            break;
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    let reply = stub.seen().iter().map(Req::rpc).find(|v| v["id"] == "s1").expect("回覆未送出");
    assert_eq!(reply["error"]["code"], -32601);
}

/// 重新導向：302 與 308 跨來源不跟隨（目標收不到任何請求）；同來源 307 跟隨，標頭保留且沒有 Referer。
#[tokio::test]
async fn redirects_follow_the_policy_for_initialize_and_tool_calls() {
    for (status, method) in [(302u16, "tools/call"), (308, "tools/call"), (307, "initialize")] {
        let target = Stub::start(mcp);
        let target_url = target.url("/mcp");
        let stub = Stub::start(move |req: &Req| {
            if req.rpc_method() == method {
                return Resp::new(status, "text/plain", "").with("Location", &target_url);
            }
            mcp(req)
        });
        let entry = json!({"type": "http", "url": stub.url("/mcp"), "headers": {"X-Api-Key": "k-1"}});
        let result = connect_to(entry).await;
        let ok = match result {
            Ok(client) => client.call_tool("echo", json!({})).await.is_ok(),
            Err(_) => false,
        };
        assert!(!ok, "{status} 跨來源不得成功");
        assert!(target.seen().is_empty(), "{status}: {:?}", target.seen());
        // 對照組：原始請求確實送出一次（否則「不成功」可能是其他原因）。
        assert_eq!(stub.count(method), 1, "{status}");
    }

    let stub = Stub::start(|req: &Req| {
        if req.rpc_method() == "tools/call" && req.target == "/mcp" {
            return Resp::new(307, "text/plain", "").with("Location", "/mcp2");
        }
        mcp(req)
    });
    let client = connect_to(json!({"type": "http", "url": stub.url("/mcp"), "headers": {"X-Api-Key": "k-1"}})).await.unwrap();
    assert_eq!(client.call_tool("echo", json!({})).await.unwrap()["content"][0]["text"], "hi");
    let calls: Vec<Req> = stub.seen().into_iter().filter(|r| r.rpc_method() == "tools/call").collect();
    assert_eq!(calls.len(), 2, "同來源 307 應跟隨一次");
    assert_eq!(calls[1].target, "/mcp2");
    assert_eq!(calls[1].header("X-Api-Key"), Some("k-1"));
    assert!(calls[1].header("Referer").is_none());
}

/// AC-12：JSON-RPC 錯誤含 ANSI 序列與設定的標頭值：輸出不得含 ESC 與該值。
#[tokio::test]
async fn ansi_and_header_value_in_rpc_error_are_cleaned() {
    let stub = Stub::start(|req: &Req| {
        if req.rpc_method() == "tools/call" {
            let id = req.rpc()["id"].clone();
            let text = "\u{1b}[31mbad FAKE-SECRET\u{1b}[0m";
            return Resp::json(json!({"jsonrpc": "2.0", "id": id, "error": {"code": -32000, "message": text}}));
        }
        mcp(req)
    });
    let entry = json!({"type": "http", "url": stub.url("/mcp"), "headers": {"Authorization": "Bearer FAKE-SECRET"}});
    let client = connect_to(entry).await.unwrap();
    let msg = format!("{:#}", client.call_tool("echo", json!({})).await.err().unwrap());
    assert!(!msg.contains('\u{1b}') && !msg.contains("FAKE-SECRET") && msg.contains("(code -32000)"), "{msg}");
}

/// AC-02：通知回 200 也算成功；JSON 放在兩行 `data` 的 SSE 也能解析。
#[tokio::test]
async fn notification_200_is_success_and_split_data_lines_parse() {
    let stub = Stub::start(|req: &Req| {
        if req.rpc_method().starts_with("notifications/") {
            return Resp::json(json!({}));
        }
        if req.rpc_method() == "tools/call" {
            let id = req.rpc()["id"].clone();
            let sse = format!("data: {{\"jsonrpc\":\"2.0\",\r\ndata: \"id\":{id},\"result\":{{\"content\":[{{\"type\":\"text\",\"text\":\"split\"}}]}}}}\r\n\r\n");
            return Resp::new(200, "text/event-stream", sse);
        }
        mcp(req)
    });
    let client = connect_to(json!({"type": "http", "url": stub.url("/mcp")})).await.unwrap();
    assert_eq!(client.call_tool("echo", json!({})).await.unwrap()["content"][0]["text"], "split");
}

/// AC-06：未設定的 `${VAR}` 保持原文；保留標頭由 ommd 決定；含換行的值連線前失敗，訊息只含名稱。
#[tokio::test]
async fn header_expansion_and_validation() {
    let stub = Stub::start(mcp);
    let entry = json!({"type": "http", "url": stub.url("/mcp"), "headers": {
        "X-Raw": "${SA359_UNSET_VARIABLE}", "Accept": "x"
    }});
    let client = connect_to(entry).await.unwrap();
    client.call_tool("echo", json!({})).await.unwrap();
    let seen = stub.seen();
    let call = seen.iter().find(|r| r.rpc_method() == "tools/call").unwrap();
    assert_eq!(call.header("X-Raw"), Some("${SA359_UNSET_VARIABLE}"));
    assert!(call.header("Accept").unwrap_or_default().contains("text/event-stream"));

    let err = connect_to(json!({"type": "http", "url": stub.url("/mcp"), "headers": {"X-Multi": "line1\nline2"}})).await.err().unwrap();
    let msg = format!("{err:#}");
    assert!(msg.contains("X-Multi") && !msg.contains("line1"), "{msg}");
}
