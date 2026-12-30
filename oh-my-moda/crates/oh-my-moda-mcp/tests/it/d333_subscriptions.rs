//! D-333 commit 3：HTTP 新版 `subscriptions/listen` 工具清單變動訂閱。
//! 使用本機串流 stub（`sa359_stream_stub`），不連外部網路。

use super::sa359_stream_stub::{StreamReq, StreamResp, StreamStub};
use oh_my_moda_config::mcp::McpConfig;
use oh_my_moda_mcp::{McpClient, McpTimeouts};
use serde_json::{json, Value};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::Duration;

const SUB_ID_KEY: &str = "io.modelcontextprotocol/subscriptionId";

fn json_reply(req: &StreamReq, result: Value) -> StreamResp {
    let body = json!({"jsonrpc": "2.0", "id": req.rpc()["id"], "result": result}).to_string();
    StreamResp::Plain { status: 200, content_type: "application/json", body, extra: vec![] }
}

fn http_config(stub: &StreamStub) -> McpConfig {
    McpConfig::from_str(&json!({"mcpServers": {"web": {"type": "http", "url": stub.url("/mcp")}}}).to_string()).unwrap()
}

fn timeouts() -> McpTimeouts {
    McpTimeouts { startup: Duration::from_secs(10), request: Duration::from_secs(10), idle: None }
}

async fn connect_to(stub: &StreamStub) -> McpClient {
    let config = http_config(stub);
    let server = config.server("web").unwrap();
    McpClient::connect("web", server, timeouts(), None).await.unwrap()
}

async fn echo(client: &McpClient) -> Value {
    client.call_tool("echo", json!({})).await.unwrap()
}

/// 新版 + `tools.listChanged: true`：`subscriptions/listen` 收到 acknowledged + result（結束並重連）。
fn listen_stub() -> StreamStub {
    let sub_count = Arc::new(AtomicUsize::new(0));
    StreamStub::start(move |req| {
        let sub_count = sub_count.clone();
        let id = req.rpc()["id"].clone();
        match req.rpc_method().as_str() {
            "server/discover" => StreamResp::Plain {
                status: 200,
                content_type: "application/json",
                body: json!({"jsonrpc": "2.0", "id": id, "result": {"resultType": "complete", "supportedVersions": ["2026-07-28"], "capabilities": {"tools": {"listChanged": true}}}}).to_string(),
                extra: vec![],
            },
            "subscriptions/listen" => {
                let n = sub_count.fetch_add(1, Ordering::SeqCst);
                // 第一次：acknowledged + result（重連）；第二次：acknowledged + error（停止）。
                let sse = if n == 0 {
                    format!(
                        "data: {{\"jsonrpc\":\"2.0\",\"method\":\"notifications/subscriptions/acknowledged\",\"params\":{{\"_meta\":{{\"{key}\":{n}}}}}}}\n\ndata: {{\"jsonrpc\":\"2.0\",\"id\":{id},\"result\":{{\"resultType\":\"complete\"}}}}\n\n",
                        key = SUB_ID_KEY
                    )
                } else {
                    format!(
                        "data: {{\"jsonrpc\":\"2.0\",\"method\":\"notifications/subscriptions/acknowledged\",\"params\":{{\"_meta\":{{\"{key}\":{n}}}}}}}\n\ndata: {{\"jsonrpc\":\"2.0\",\"id\":{id},\"error\":{{\"code\":-32600,\"message\":\"stop\"}}}}\n\n",
                        key = SUB_ID_KEY
                    )
                };
                StreamResp::Plain { status: 200, content_type: "text/event-stream", body: sse, extra: vec![] }
            }
            "tools/list" => json_reply(req, json!({"tools": [{"name": "echo", "inputSchema": {"type": "object"}}]})),
            "tools/call" => json_reply(req, json!({"content": [{"type": "text", "text": "hi"}], "isError": false})),
            _ => StreamResp::Plain { status: 400, content_type: "application/json", body: json!({"jsonrpc": "2.0", "id": id, "error": {"code": -32601, "message": "method not found"}}).to_string(), extra: vec![] },
        }
    })
}

/// 新版 + `tools.listChanged: false`：不訂閱。
fn no_listen_stub() -> StreamStub {
    StreamStub::start(move |req| {
        let id = req.rpc()["id"].clone();
        match req.rpc_method().as_str() {
            "server/discover" => StreamResp::Plain {
                status: 200,
                content_type: "application/json",
                body: json!({"jsonrpc": "2.0", "id": id, "result": {"resultType": "complete", "supportedVersions": ["2026-07-28"], "capabilities": {"tools": {}}}}).to_string(),
                extra: vec![],
            },
            "tools/list" => json_reply(req, json!({"tools": [{"name": "echo", "inputSchema": {"type": "object"}}]})),
            "tools/call" => json_reply(req, json!({"content": [{"type": "text", "text": "hi"}], "isError": false})),
            _ => StreamResp::Plain { status: 400, content_type: "application/json", body: json!({"jsonrpc": "2.0", "id": id, "error": {"code": -32601, "message": "method not found"}}).to_string(), extra: vec![] },
        }
    })
}

/// 舊版：不訂閱。
fn legacy_stub() -> StreamStub {
    StreamStub::start(move |req| {
        let id = req.rpc()["id"].clone();
        match req.rpc_method().as_str() {
            "initialize" => StreamResp::Plain {
                status: 200,
                content_type: "application/json",
                body: json!({"jsonrpc": "2.0", "id": id, "result": {"protocolVersion": "2025-06-18", "capabilities": {"tools": {}}}}).to_string(),
                extra: vec![("Mcp-Session-Id", "sess-1")],
            },
            "tools/list" => json_reply(req, json!({"tools": [{"name": "echo", "inputSchema": {"type": "object"}}]})),
            "tools/call" => json_reply(req, json!({"content": [{"type": "text", "text": "hi"}], "isError": false})),
            _ => StreamResp::Plain { status: 400, content_type: "application/json", body: json!({"jsonrpc": "2.0", "id": id, "error": {"code": -32601, "message": "method not found"}}).to_string(), extra: vec![] },
        }
    })
}

fn header_val(headers: &[(String, String)], name: &str) -> Option<String> {
    headers.iter().find(|(k, _)| k.eq_ignore_ascii_case(name)).map(|(_, v)| v.clone())
}

fn subscribes(stub: &StreamStub) -> usize {
    stub.seen().iter().filter(|r| r.rpc_method() == "subscriptions/listen").count()
}

#[tokio::test]
async fn new_version_subscribes_with_mcp_method_and_meta() {
    let stub = listen_stub();
    let client = connect_to(&stub).await;
    // 等第一次 `subscriptions/listen` 出現（推送背景工作非同步執行）。
    for _ in 0..200 {
        if subscribes(&stub) >= 1 {
            break;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    let seen = stub.seen();
    let listens: Vec<StreamReq> = seen.iter().filter(|r| r.rpc_method() == "subscriptions/listen").cloned().collect();
    assert!(!listens.is_empty(), "應送 subscriptions/listen：{:?}", seen);
    let sub = &listens[0];
    assert_eq!(header_val(&sub.headers, "Mcp-Method"), Some("subscriptions/listen".to_string()));
    let params_value = sub.rpc();
    let params = params_value.get("params").expect("應有 params");
    assert_eq!(params["notifications"], json!({"toolsListChanged": true}));
    let meta = params.get("_meta").expect("應有 _meta");
    assert!(!meta["io.modelcontextprotocol/protocolVersion"].is_null(), "缺少 protocolVersion");
    assert!(!meta["io.modelcontextprotocol/clientCapabilities"].is_null(), "缺少 clientCapabilities");
    assert!(!meta["io.modelcontextprotocol/clientInfo"].is_null(), "缺少 clientInfo");
    // 工具仍可用。
    assert_eq!(echo(&client).await["content"][0]["text"], "hi");
}

#[tokio::test]
async fn not_subscribed_without_capability() {
    // 新版 `listChanged: false`。
    let stub = no_listen_stub();
    let client = connect_to(&stub).await;
    tokio::time::sleep(Duration::from_millis(300)).await;
    assert_eq!(subscribes(&stub), 0, "listChanged:false 不應訂閱");
    assert_eq!(echo(&client).await["content"][0]["text"], "hi");
}

#[tokio::test]
async fn legacy_not_subscribed() {
    let stub = legacy_stub();
    let client = connect_to(&stub).await;
    tokio::time::sleep(Duration::from_millis(300)).await;
    assert_eq!(subscribes(&stub), 0, "舊版不應訂閱");
    assert_eq!(echo(&client).await["content"][0]["text"], "hi");
}

#[tokio::test]
async fn subscription_error_stops_but_tools_usable() {
    let stub = listen_stub(); // 第二次 `subscriptions/listen` 回 error → 停止
    let client = connect_to(&stub).await;
    // 等第一次訂閱；推送工作會重連，第二次收到 error 後停止。
    for _ in 0..400 {
        if subscribes(&stub) >= 2 {
            break;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    assert!(subscribes(&stub) >= 2, "應送兩次訂閱後停止：{}", subscribes(&stub));
    // 工具仍可用。
    assert_eq!(echo(&client).await["content"][0]["text"], "hi");
}

#[tokio::test]
async fn re_subscription_sets_tools_changed() {
    let stub = listen_stub();
    let client = connect_to(&stub).await;
    // 第一次訂閱不設 tools_changed；第二次（重新訂閱）設為 true。
    for _ in 0..400 {
        if client.take_tools_changed() {
            break;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    assert!(client.take_tools_changed(), "重新訂閱後 tools_changed 應為 true");
    assert_eq!(echo(&client).await["content"][0]["text"], "hi");
}
