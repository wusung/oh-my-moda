//! D-333（REQ-261，HTTP 部分）：工具參數標頭 `Mcp-Param-*`、不合規格的工具，以及 `-32020` 重試。
//!
//! 標註規則的逐條測試在 `src/http/param_headers/tests.rs`。不連外部網路。

use super::sa359_stream_stub::{StreamReq, StreamResp, StreamStub};
use oh_my_moda_config::mcp::McpConfig;
use oh_my_moda_mcp::{McpClient, McpTimeouts};
use serde_json::{json, Value};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

fn reply(req: &StreamReq, status: u16, mut body: Value) -> StreamResp {
    body["jsonrpc"] = json!("2.0");
    body["id"] = req.rpc()["id"].clone();
    StreamResp::Plain { status, content_type: "application/json", body: body.to_string(), extra: vec![] }
}

fn tool(name: &str, properties: Value) -> Value {
    json!({"name": name, "inputSchema": {"type": "object", "properties": properties}})
}

fn region(header: &str) -> Value {
    json!({"region": {"type": "string", "x-mcp-header": header}})
}

/// `tools/list`、`tools/call` 由參數決定；`modern` 為 false 時只認得 `initialize`。
fn server(
    modern: bool,
    list: impl Fn(&StreamReq) -> Value + Send + Sync + 'static,
    call: impl Fn(&StreamReq) -> StreamResp + Send + Sync + 'static,
) -> StreamStub {
    StreamStub::start(move |req| match req.rpc_method().as_str() {
        "server/discover" if modern => reply(req, 200, json!({"result": {"supportedVersions": ["2026-07-28"], "capabilities": {"tools": {}}}})),
        "initialize" if !modern => reply(req, 200, json!({"result": {"protocolVersion": "2025-11-25", "capabilities": {"tools": {}}}})),
        "tools/list" => reply(req, 200, json!({"result": list(req)})),
        "tools/call" => call(req),
        method if method.starts_with("notifications/") => {
            StreamResp::Plain { status: 202, content_type: "text/plain", body: String::new(), extra: vec![] }
        }
        _ => reply(req, 200, json!({"error": {"code": -32601, "message": "Method not found"}})),
    })
}

fn called(req: &StreamReq) -> StreamResp {
    reply(req, 200, json!({"result": {"content": [{"type": "text", "text": "ok"}], "isError": false}}))
}

fn mismatch(req: &StreamReq, status: u16) -> StreamResp {
    reply(req, status, json!({"error": {"code": -32020, "message": "header mismatch"}}))
}

async fn connect(stub: &StreamStub) -> McpClient {
    let config = json!({"mcpServers": {"web": {"type": "http", "url": stub.url("/mcp")}}}).to_string();
    let config = McpConfig::from_str(&config).unwrap();
    let limit = Duration::from_secs(10);
    let timeouts = McpTimeouts { startup: limit, request: limit, tool_call: limit, idle: None, stdio_idle: None };
    McpClient::connect("web", config.server("web").unwrap(), timeouts, None).await.unwrap()
}

async fn names(client: &McpClient) -> Vec<String> {
    let tools = client.list_tools().await.unwrap();
    tools.iter().map(|tool| tool["name"].as_str().unwrap().to_string()).collect()
}

/// 每次 `tools/call` 的 `Mcp-Param-*` 標頭（名稱小寫、已排序）。
fn param_headers(stub: &StreamStub) -> Vec<Vec<(String, String)>> {
    let calls = stub.seen().into_iter().filter(|req| req.rpc_method() == "tools/call");
    let params = |req: StreamReq| {
        let lower = req.headers.into_iter().map(|(name, value)| (name.to_ascii_lowercase(), value));
        let mut found: Vec<_> = lower.filter(|(name, _)| name.starts_with("mcp-param-")).collect();
        found.sort();
        found
    };
    calls.map(params).collect()
}

fn pair(name: &str, value: &str) -> (String, String) {
    (name.to_string(), value.to_string())
}

/// 字串、整數、布林、巢狀屬性都寫進標頭；沒有值與 `null` 不寫，沒有標註的參數與工具也不寫。
#[tokio::test]
async fn annotated_parameters_are_sent_as_headers() {
    let tools = json!([
        tool("query", json!({
            "region": {"type": "string", "x-mcp-header": "Region"},
            "limit": {"type": "integer", "x-mcp-header": "Limit"},
            "options": {"type": "object", "properties": {"dry": {"type": "boolean", "x-mcp-header": "Dry-Run"}}},
            "sql": {"type": "string"},
        })),
        tool("plain", json!({"region": {"type": "string"}})),
    ]);
    let stub = server(true, move |_| json!({"tools": tools}), called);
    let client = connect(&stub).await;
    assert_eq!(names(&client).await, ["query", "plain"]);
    let all = json!({"region": "世界", "limit": 5, "options": {"dry": true}, "sql": "select 1"});
    for (tool, arguments) in [("query", all), ("query", json!({"region": null, "sql": "x"})), ("plain", json!({"region": "us"}))] {
        client.call_tool(tool, arguments).await.unwrap();
    }
    let expected = vec![pair("mcp-param-dry-run", "true"), pair("mcp-param-limit", "5"), pair("mcp-param-region", "=?base64?5LiW55WM?=")];
    assert_eq!(param_headers(&stub), [expected, vec![], vec![]]);
}

/// 標註分散在兩頁時都有效；不合規格的工具不在清單，其他工具照常使用。
#[tokio::test]
async fn invalid_tools_are_left_out_of_every_page() {
    let list = |req: &StreamReq| match req.rpc()["params"]["cursor"].as_str() {
        None => json!({"tools": [tool("first", region("Region")), tool("bad", region("a b"))], "nextCursor": "2"}),
        Some(_) => json!({"tools": [tool("second", region("Zone"))]}),
    };
    let stub = server(true, list, called);
    let client = connect(&stub).await;
    assert_eq!(names(&client).await, ["first", "second"]);
    for tool in ["first", "second"] {
        client.call_tool(tool, json!({"region": "us"})).await.unwrap();
    }
    assert_eq!(param_headers(&stub), [[pair("mcp-param-region", "us")], [pair("mcp-param-zone", "us")]]);
}

/// 舊版伺服器不受影響：工具都在，呼叫不加標頭，也不因 `-32020` 重試。
#[tokio::test]
async fn legacy_servers_are_unaffected() {
    let list = |_: &StreamReq| json!({"tools": [tool("first", region("Region")), tool("bad", region("a b"))]});
    let stub = server(false, list, |req| mismatch(req, 200));
    let client = connect(&stub).await;
    assert_eq!(names(&client).await, ["first", "bad"]);
    client.call_tool("first", json!({"region": "us"})).await.unwrap_err();
    assert_eq!(param_headers(&stub), [vec![]]);
    let list_or_call = stub.seen().into_iter().filter(|req| req.rpc_method().starts_with("tools/"));
    assert!(list_or_call.into_iter().all(|req| req.header("Mcp-Method").is_none()));
}

/// 標註改變後第一次呼叫被拒：重新列出工具，以新的標頭再送一次。
#[tokio::test]
async fn header_mismatch_lists_the_tools_again_and_retries_once() {
    for status in [400, 200] {
        let lists = AtomicUsize::new(0);
        let list = move |_: &StreamReq| {
            let name = if lists.fetch_add(1, Ordering::SeqCst) == 0 { "Old" } else { "New" };
            json!({"tools": [tool("query", region(name))]})
        };
        let call = move |req: &StreamReq| if req.header("Mcp-Param-New").is_some() { called(req) } else { mismatch(req, status) };
        let stub = server(true, list, call);
        let client = connect(&stub).await;
        names(&client).await;
        let out = client.call_tool("query", json!({"region": "us"})).await.unwrap();
        assert_eq!(out["content"][0]["text"], "ok", "HTTP {status}");
        assert_eq!(param_headers(&stub), [[pair("mcp-param-old", "us")], [pair("mcp-param-new", "us")]], "HTTP {status}");
        assert_eq!(stub.count_rpc("tools/list"), 2, "HTTP {status}");
    }
}

/// 第二次仍被拒就回報，不再重試；其他錯誤完全不重試。
#[tokio::test]
async fn retries_only_once_and_only_for_header_mismatch() {
    for (code, calls) in [(-32020, 2), (-32602, 1)] {
        let call = move |req: &StreamReq| reply(req, 400, json!({"error": {"code": code, "message": "stub says no"}}));
        let stub = server(true, |_| json!({"tools": [tool("query", region("Region"))]}), call);
        let client = connect(&stub).await;
        names(&client).await;
        let error = client.call_tool("query", json!({"region": "us"})).await.unwrap_err();
        assert!(error.to_string().contains("stub says no"), "{code}：{error}");
        assert_eq!((stub.count_rpc("tools/call"), stub.count_rpc("tools/list")), (calls, calls), "{code}");
    }
}
