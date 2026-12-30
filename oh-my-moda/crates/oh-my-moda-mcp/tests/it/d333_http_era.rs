//! D-333 commit 1：HTTP 傳輸新舊版協定判斷與新版請求標頭。
//! 使用 `sa359_stream_stub::StreamStub` 作為本機 HTTP stub；不連外部網路。

use oh_my_moda_config::mcp::McpConfig;
use oh_my_moda_mcp::{McpClient, McpTimeouts};
use serde_json::{json, Value};
use std::time::Duration;

use super::sa359_stream_stub::{StreamResp, StreamStub};

fn http_entry(url: &str) -> Value {
    json!({"type": "http", "url": url})
}

async fn connect_to(url: &str) -> McpClient {
    let config = McpConfig::from_str(&json!({"mcpServers": {"web": http_entry(url)}}).to_string()).unwrap();
    let server = config.server("web").unwrap();
    let timeouts = McpTimeouts { startup: Duration::from_secs(10), request: Duration::from_secs(10), ..McpTimeouts::default() };
    McpClient::connect("web", server, timeouts, None).await.unwrap()
}

/// 新版伺服器：`server/discover` 回傳 capabilities，`tools/list`、`tools/call` 正常回應。
fn new_server() -> StreamStub {
    StreamStub::start(move |req: &super::sa359_stream_stub::StreamReq| {
        let id = req.rpc()["id"].clone();
        match req.rpc_method().as_str() {
            "server/discover" => StreamResp::Plain {
                status: 200,
                content_type: "application/json",
                body: json!({"jsonrpc": "2.0", "id": id, "result": {
                    "capabilities": {"tools": {"listChanged": false}},
                    "instructions": "test",
                    "_meta": {"io.modelcontextprotocol/serverInfo": {"name": "stub", "version": "1"}}
                }}).to_string(),
                extra: vec![],
            },
            "tools/list" => StreamResp::Plain {
                status: 200,
                content_type: "application/json",
                body: json!({"jsonrpc": "2.0", "id": id, "result": {"tools": [{"name": "echo", "inputSchema": {"type": "object"}}]}}).to_string(),
                extra: vec![],
            },
            "tools/call" => StreamResp::Plain {
                status: 200,
                content_type: "application/json",
                body: json!({"jsonrpc": "2.0", "id": id, "result": {"content": [{"type": "text", "text": "hi"}], "isError": false}}).to_string(),
                extra: vec![],
            },
            "resources/read" => StreamResp::Plain {
                status: 200,
                content_type: "application/json",
                body: json!({"jsonrpc": "2.0", "id": id, "result": {"contents": [{"uri": "file:///x", "mimeType": "text/plain", "text": "x"}]}}).to_string(),
                extra: vec![],
            },
            _ => StreamResp::Plain {
                status: 400,
                content_type: "application/json",
                body: json!({"jsonrpc": "2.0", "error": {"code": -32601, "message": "method not found"}}).to_string(),
                extra: vec![],
            },
        }
    })
}

/// 舊版伺服器：`server/discover` 回 `-32601`（方法未找到），`initialize` 正常回應。
fn legacy_server() -> StreamStub {
    StreamStub::start(move |req: &super::sa359_stream_stub::StreamReq| {
        let id = req.rpc()["id"].clone();
        match req.rpc_method().as_str() {
            "server/discover" => StreamResp::Plain {
                status: 200,
                content_type: "application/json",
                body: json!({"jsonrpc": "2.0", "id": id, "error": {"code": -32601, "message": "method not found"}}).to_string(),
                extra: vec![],
            },
            "initialize" => StreamResp::Plain {
                status: 200,
                content_type: "application/json",
                body: json!({"jsonrpc": "2.0", "id": id, "result": {
                    "protocolVersion": "2025-06-18", "capabilities": {"tools": {}}, "serverInfo": {"name": "stub", "version": "1"}
                }}).to_string(),
                extra: vec![("Mcp-Session-Id", "sess-1")],
            },
            "tools/list" => StreamResp::Plain {
                status: 200,
                content_type: "application/json",
                body: json!({"jsonrpc": "2.0", "id": id, "result": {"tools": [{"name": "echo", "inputSchema": {"type": "object"}}]}}).to_string(),
                extra: vec![],
            },
            "tools/call" => StreamResp::Plain {
                status: 200,
                content_type: "application/json",
                body: json!({"jsonrpc": "2.0", "id": id, "result": {"content": [{"type": "text", "text": "hi"}], "isError": false}}).to_string(),
                extra: vec![],
            },
            _ => StreamResp::Plain {
                status: 400,
                content_type: "application/json",
                body: json!({"jsonrpc": "2.0", "error": {"code": -32601, "message": "method not found"}}).to_string(),
                extra: vec![],
            },
        }
    })
}

/// `server/discover` 回 400 JSON-RPC 錯誤（帶 `error.data.supported`）。
fn discover_error_server(supported: Vec<&'static str>) -> StreamStub {
    StreamStub::start(move |req: &super::sa359_stream_stub::StreamReq| {
        let id = req.rpc()["id"].clone();
        if req.rpc_method() == "server/discover" {
            return StreamResp::Plain {
                status: 400,
                content_type: "application/json",
                body: json!({"jsonrpc": "2.0", "id": id, "error": {
                    "code": -32022, "message": "unsupported version", "data": {"supported": supported}
                }}).to_string(),
                extra: vec![],
            };
        }
        StreamResp::Plain {
            status: 200,
            content_type: "application/json",
            body: json!({"jsonrpc": "2.0", "id": id, "result": {}}).to_string(),
            extra: vec![],
        }
    })
}

/// `server/discover` 回 400 JSON-RPC 錯誤（-32020 / -32021）。
fn discover_rpc_error_server(code: i64) -> StreamStub {
    StreamStub::start(move |req: &super::sa359_stream_stub::StreamReq| {
        if req.rpc_method() == "server/discover" {
            let id = req.rpc()["id"].clone();
            return StreamResp::Plain {
                status: 400,
                content_type: "application/json",
                body: json!({"jsonrpc": "2.0", "id": id, "error": {"code": code, "message": "server error", "data": {"info": "detail"}}}).to_string(),
                extra: vec![],
            };
        }
        StreamResp::Plain {
            status: 200,
            content_type: "application/json",
            body: json!({"jsonrpc": "2.0", "id": req.rpc()["id"], "result": {}}).to_string(),
            extra: vec![],
        }
    })
}

/// 最後一個請求的 Mcp-Method / Mcp-Name / Mcp-Session-Id / MCP-Protocol-Version / _meta 檢查。
fn last_req(stub: &StreamStub) -> super::sa359_stream_stub::StreamReq {
    let seen = stub.seen();
    seen.last().expect("至少應有一個請求").clone()
}

fn header_val(headers: &[(String, String)], name: &str) -> Option<String> {
    headers.iter().find(|(k, _)| k.eq_ignore_ascii_case(name)).map(|(_, v)| v.clone())
}

#[tokio::test]
async fn new_server_no_initialize_meta_and_method_headers() {
    let stub = new_server();
    let client = connect_to(&stub.url("/mcp")).await;
    let out = client.call_tool("echo", json!({})).await.unwrap();
    assert_eq!(out["content"][0]["text"], "hi");

    // 不應有 initialize / notifications/initialized / GET。
    let methods: Vec<String> = stub.seen().iter().map(|r| r.method.clone()).collect();
    assert!(!methods.iter().any(|m| m == "GET"), "不應有 GET: {methods:?}");
    let rpc_methods: Vec<String> = stub.seen().iter().map(|r| r.rpc_method()).collect();
    assert!(!rpc_methods.iter().any(|m| m == "initialize"), "不應有 initialize: {rpc_methods:?}");

    // tools/call 應有 Mcp-Method、Mcp-Name、MCP-Protocol-Version，無 Mcp-Session-Id。
    let call = last_req(&stub);
    assert_eq!(header_val(&call.headers, "Mcp-Method"), Some("tools/call".to_string()));
    assert_eq!(header_val(&call.headers, "Mcp-Name"), Some("echo".to_string()));
    assert_eq!(header_val(&call.headers, "MCP-Protocol-Version"), Some("2026-07-28".to_string()));
    assert!(header_val(&call.headers, "Mcp-Session-Id").is_none(), "新版不應有 Mcp-Session-Id: {call:?}");

    // 本文 params 應帶 _meta 三欄。
    let params = call.rpc().get("params").expect("應有 params");
    let meta = params.get("_meta").expect("應有 _meta");
    assert_eq!(meta["io.modelcontextprotocol/protocolVersion"], "2026-07-28");
    assert!(meta.get("io.modelcontextprotocol/clientCapabilities").is_some());
    assert!(meta.get("io.modelcontextprotocol/clientInfo").is_some());
}

#[tokio::test]
async fn legacy_server_discover_minus_32601_falls_back_to_initialize() {
    let stub = legacy_server();
    let client = connect_to(&stub.url("/mcp")).await;
    let out = client.call_tool("echo", json!({})).await.unwrap();
    assert_eq!(out["content"][0]["text"], "hi");

    // 應有 initialize，不應有 _meta / Mcp-Method。
    let rpc_methods: Vec<String> = stub.seen().iter().map(|r| r.rpc_method()).collect();
    assert!(rpc_methods.iter().any(|m| m == "initialize"), "應有 initialize: {rpc_methods:?}");

    let init_req = stub.seen().iter().find(|r| r.rpc_method() == "initialize").expect("應有 initialize");
    let params = init_req.rpc().get("params").expect("應有 params");
    assert!(params.get("_meta").is_none(), "舊版不應有 _meta: {init_req:?}");
    assert!(header_val(&init_req.headers, "Mcp-Method").is_none(), "舊版不應有 Mcp-Method");
}

#[tokio::test]
async fn discover_minus_32022_supported_contains_new_version_is_modern() {
    let stub = discover_error_server(vec!["2026-07-28", "2025-06-18"]);
    let client = connect_to(&stub.url("/mcp")).await;
    let out = client.call_tool("echo", json!({})).await.unwrap();
    assert_eq!(out["content"][0]["text"], "hi");

    // 探測回 -32022 且 supported 含 2026-07-28 → 採用新版，不送 initialize。
    let rpc_methods: Vec<String> = stub.seen().iter().map(|r| r.rpc_method()).collect();
    assert!(!rpc_methods.iter().any(|m| m == "initialize"), "不應有 initialize: {rpc_methods:?}");
    assert!(rpc_methods.iter().any(|m| m == "server/discover"), "應有 server/discover: {rpc_methods:?}");

    let call = last_req(&stub);
    assert_eq!(header_val(&call.headers, "Mcp-Method"), Some("tools/call".to_string()));
}

#[tokio::test]
async fn discover_minus_32022_only_old_version_is_legacy() {
    let stub = discover_error_server(vec!["2025-11-25"]);
    let client = connect_to(&stub.url("/mcp")).await;
    let out = client.call_tool("echo", json!({})).await.unwrap();
    assert_eq!(out["content"][0]["text"], "hi");

    // supported 只有舊版 → 回退 initialize。
    let rpc_methods: Vec<String> = stub.seen().iter().map(|r| r.rpc_method()).collect();
    assert!(rpc_methods.iter().any(|m| m == "initialize"), "應有 initialize: {rpc_methods:?}");
    let init_req = stub.seen().iter().find(|r| r.rpc_method() == "initialize").expect("應有 initialize");
    assert!(header_val(&init_req.headers, "Mcp-Method").is_none());
}

#[tokio::test]
async fn discover_minus_32022_only_future_version_errors_no_initialize() {
    let stub = discover_error_server(vec!["2099-01-01"]);
    let result = connect_to(&stub.url("/mcp")).await.call_tool("echo", json!({})).await;
    assert!(result.is_err(), "應報錯，不送 initialize: {result:?}");

    let rpc_methods: Vec<String> = stub.seen().iter().map(|r| r.rpc_method()).collect();
    assert!(!rpc_methods.iter().any(|m| m == "initialize"), "不應有 initialize: {rpc_methods:?}");
}

#[tokio::test]
async fn discover_minus_32020_errors_with_message_no_initialize() {
    let stub = discover_rpc_error_server(-32020);
    let result = connect_to(&stub.url("/mcp")).await.call_tool("echo", json!({})).await;
    assert!(result.is_err(), "應報錯: {result:?}");
    let err = result.unwrap_err().to_string();
    assert!(err.contains("server error"), "錯誤應含伺服器訊息: {err}");

    let rpc_methods: Vec<String> = stub.seen().iter().map(|r| r.rpc_method()).collect();
    assert!(!rpc_methods.iter().any(|m| m == "initialize"), "不應有 initialize: {rpc_methods:?}");
}

#[tokio::test]
async fn second_connection_legacy_no_probe_modern_still_probes() {
    // 舊版：第二次不探測。
    let stub = legacy_server();
    let url = stub.url("/mcp");
    {
        let client = connect_to(&url).await;
        let _ = client.call_tool("echo", json!({})).await.unwrap();
    }
    let first_probes = stub.count_rpc("server/discover");
    {
        let client = connect_to(&url).await;
        let _ = client.call_tool("echo", json!({})).await.unwrap();
    }
    let second_probes = stub.count_rpc("server/discover");
    assert_eq!(first_probes, second_probes, "舊版第二次不應再探測");

    // 新版：第二次仍探測，不送 initialize。
    let stub = new_server();
    let url = stub.url("/mcp");
    {
        let client = connect_to(&url).await;
        let _ = client.call_tool("echo", json!({})).await.unwrap();
    }
    let first_probes = stub.count_rpc("server/discover");
    {
        let client = connect_to(&url).await;
        let _ = client.call_tool("echo", json!({})).await.unwrap();
    }
    let second_probes = stub.count_rpc("server/discover");
    assert!(second_probes > first_probes, "新版第二次仍應探測: {first_probes} -> {second_probes}");
    let rpc_methods: Vec<String> = stub.seen().iter().map(|r| r.rpc_method()).collect();
    assert!(!rpc_methods.iter().any(|m| m == "initialize"), "新版不應有 initialize: {rpc_methods:?}");
}

#[tokio::test]
async fn resources_read_has_mcp_name_uri() {
    let stub = new_server();
    let client = connect_to(&stub.url("/mcp")).await;
    let _ = client.read_resource("file:///x").await.unwrap();
    let req = last_req(&stub);
    assert_eq!(header_val(&req.headers, "Mcp-Method"), Some("resources/read".to_string()));
    assert_eq!(header_val(&req.headers, "Mcp-Name"), Some("file:///x".to_string()));
}
