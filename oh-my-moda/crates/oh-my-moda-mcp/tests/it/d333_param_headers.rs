//! D-333 commit 2：工具參數標頭（`Mcp-Param-*`）與 `-32020` 重試。
//! 使用 `sa359_stream_stub::StreamStub` 作為本機 HTTP stub；不連外部網路。

use oh_my_moda_config::mcp::McpConfig;
use oh_my_moda_mcp::{McpClient, McpTimeouts};
use serde_json::{json, Value};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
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

/// `server/discover` 回新版；`tools/list` 回兩個工具：
/// - `echo`：`inputSchema.properties.region` 帶 `x-mcp-header: "Region"`
/// - `plain`：沒有 `x-mcp-header`
fn header_server() -> StreamStub {
    StreamStub::start(move |req: &super::sa359_stream_stub::StreamReq| {
        let id = req.rpc()["id"].clone();
        match req.rpc_method().as_str() {
            "server/discover" => StreamResp::Plain {
                status: 200,
                content_type: "application/json",
                body: json!({"jsonrpc": "2.0", "id": id, "result": {
                    "capabilities": {"tools": {"listChanged": false}},
                    "_meta": {"io.modelcontextprotocol/serverInfo": {"name": "stub", "version": "1"}}
                }}).to_string(),
                extra: vec![],
            },
            "tools/list" => StreamResp::Plain {
                status: 200,
                content_type: "application/json",
                body: json!({"jsonrpc": "2.0", "id": id, "result": {
                    "tools": [
                        {"name": "echo", "inputSchema": {"type": "object", "properties": {
                            "region": {"type": "string", "x-mcp-header": "Region"},
                            "query": {"type": "string"}
                        }}},
                        {"name": "plain", "inputSchema": {"type": "object", "properties": {}}}
                    ]
                }}).to_string(),
                extra: vec![],
            },
            "tools/call" => StreamResp::Plain {
                status: 200,
                content_type: "application/json",
                body: json!({"jsonrpc": "2.0", "id": id, "result": {"content": [{"type": "text", "text": "ok"}], "isError": false}}).to_string(),
                extra: vec![],
            },
            _ => StreamResp::Plain {
                status: 400,
                content_type: "application/json",
                body: json!({"jsonrpc": "2.0", "id": id, "error": {"code": -32601, "message": "method not found"}}).to_string(),
                extra: vec![],
            },
        }
    })
}

/// `tools/call echo` 第一次回 `-32020`，之後回成功（用於「重試一次成功」）。
fn mismatch_server() -> StreamStub {
    let count = Arc::new(AtomicUsize::new(0));
    let count_c = count.clone();
    StreamStub::start(move |req: &super::sa359_stream_stub::StreamReq| {
        let id = req.rpc()["id"].clone();
        match req.rpc_method().as_str() {
            "server/discover" => StreamResp::Plain {
                status: 200,
                content_type: "application/json",
                body: json!({"jsonrpc": "2.0", "id": id, "result": {
                    "capabilities": {"tools": {"listChanged": false}},
                    "_meta": {}
                }}).to_string(),
                extra: vec![],
            },
            "tools/list" => StreamResp::Plain {
                status: 200,
                content_type: "application/json",
                body: json!({"jsonrpc": "2.0", "id": id, "result": {
                    "tools": [{"name": "echo", "inputSchema": {"type": "object", "properties": {
                        "region": {"type": "string", "x-mcp-header": "Region"}
                    }}}]
                }}).to_string(),
                extra: vec![],
            },
            "tools/call" => {
                let n = count_c.fetch_add(1, Ordering::SeqCst);
                if n == 0 {
                    StreamResp::Plain {
                        status: 400,
                        content_type: "application/json",
                        body: json!({"jsonrpc": "2.0", "id": id, "error": {"code": -32020, "message": "header mismatch"}}).to_string(),
                        extra: vec![],
                    }
                } else {
                    StreamResp::Plain {
                        status: 200,
                        content_type: "application/json",
                        body: json!({"jsonrpc": "2.0", "id": id, "result": {"content": [{"type": "text", "text": "ok"}], "isError": false}}).to_string(),
                        extra: vec![],
                    }
                }
            }
            _ => StreamResp::Plain {
                status: 400,
                content_type: "application/json",
                body: json!({"jsonrpc": "2.0", "id": id, "error": {"code": -32601, "message": "method not found"}}).to_string(),
                extra: vec![],
            },
        }
    })
}

/// `tools/call echo` 每次都回 `-32020`（用於「第二次失敗不再重試」）。
fn mismatch_always_server() -> StreamStub {
    StreamStub::start(move |req: &super::sa359_stream_stub::StreamReq| {
        let id = req.rpc()["id"].clone();
        match req.rpc_method().as_str() {
            "server/discover" => StreamResp::Plain {
                status: 200,
                content_type: "application/json",
                body: json!({"jsonrpc": "2.0", "id": id, "result": {
                    "capabilities": {"tools": {"listChanged": false}},
                    "_meta": {}
                }}).to_string(),
                extra: vec![],
            },
            "tools/list" => StreamResp::Plain {
                status: 200,
                content_type: "application/json",
                body: json!({"jsonrpc": "2.0", "id": id, "result": {
                    "tools": [{"name": "echo", "inputSchema": {"type": "object", "properties": {
                        "region": {"type": "string", "x-mcp-header": "Region"}
                    }}}]
                }}).to_string(),
                extra: vec![],
            },
            "tools/call" => StreamResp::Plain {
                status: 400,
                content_type: "application/json",
                body: json!({"jsonrpc": "2.0", "id": id, "error": {"code": -32020, "message": "header mismatch"}}).to_string(),
                extra: vec![],
            },
            _ => StreamResp::Plain {
                status: 400,
                content_type: "application/json",
                body: json!({"jsonrpc": "2.0", "id": id, "error": {"code": -32601, "message": "method not found"}}).to_string(),
                extra: vec![],
            },
        }
    })
}

fn last_req(stub: &StreamStub) -> super::sa359_stream_stub::StreamReq {
    let seen = stub.seen();
    seen.last().expect("至少應有一個請求").clone()
}

fn header_val(headers: &[(String, String)], name: &str) -> Option<String> {
    headers.iter().find(|(k, _)| k.eq_ignore_ascii_case(name)).map(|(_, v)| v.clone())
}

#[tokio::test]
async fn mcp_param_headers_are_added_for_tools_call() {
    let stub = header_server();
    let client = connect_to(&stub.url("/mcp")).await;
    let out = client.call_tool("echo", json!({"region": "us-west1", "query": "select 1"})).await.unwrap();
    assert_eq!(out["content"][0]["text"], "ok");

    let call = last_req(&stub);
    assert_eq!(header_val(&call.headers, "Mcp-Method"), Some("tools/call".to_string()));
    assert_eq!(header_val(&call.headers, "Mcp-Name"), Some("echo".to_string()));
    assert_eq!(header_val(&call.headers, "Mcp-Param-Region"), Some("us-west1".to_string()));
    assert!(header_val(&call.headers, "Mcp-Session-Id").is_none());
}

#[tokio::test]
async fn mcp_param_header_encoding_non_ascii() {
    let stub = header_server();
    let client = connect_to(&stub.url("/mcp")).await;
    let _ = client.call_tool("echo", json!({"region": "Hello, 世界", "query": "q"})).await.unwrap();
    let call = last_req(&stub);
    assert_eq!(header_val(&call.headers, "Mcp-Param-Region"), Some("=?base64?SGVsbG8sIOS4lueVjA==?=".to_string()));
}

#[tokio::test]
async fn null_and_missing_argument_omit_header() {
    let stub = header_server();
    let client = connect_to(&stub.url("/mcp")).await;
    let _ = client.call_tool("echo", json!({"region": Value::Null, "query": "q"})).await.unwrap();
    let call = last_req(&stub);
    assert!(header_val(&call.headers, "Mcp-Param-Region").is_none(), "null 不應加標頭: {call:?}");

    let _ = client.call_tool("echo", json!({"query": "q"})).await.unwrap();
    let call = last_req(&stub);
    assert!(header_val(&call.headers, "Mcp-Param-Region").is_none(), "缺值不應加標頭: {call:?}");
}

#[tokio::test]
async fn tool_without_x_mcp_header_not_affected() {
    let stub = header_server();
    let client = connect_to(&stub.url("/mcp")).await;
    let _ = client.call_tool("plain", json!({})).await.unwrap();
    let call = last_req(&stub);
    assert_eq!(header_val(&call.headers, "Mcp-Method"), Some("tools/call".to_string()));
    assert_eq!(header_val(&call.headers, "Mcp-Name"), Some("plain".to_string()));
    assert!(header_val(&call.headers, "Mcp-Param-Region").is_none());
}

#[tokio::test]
async fn mismatch_minus_32020_retries_once_then_succeeds() {
    let stub = mismatch_server();
    let client = connect_to(&stub.url("/mcp")).await;
    let out = client.call_tool("echo", json!({"region": "us-west1"})).await.unwrap();
    assert_eq!(out["content"][0]["text"], "ok");

    let calls = stub.count_rpc("tools/call");
    let lists = stub.count_rpc("tools/list");
    assert_eq!(calls, 2, "tools/call 應重試一次：{calls}");
    assert!(lists >= 2, "tools/list 應重新取得：{lists}");
    let seen = stub.seen();
    let tool_calls: Vec<&super::sa359_stream_stub::StreamReq> = seen.iter().filter(|r| r.rpc_method() == "tools/call").collect();
    let last_call = tool_calls.last().expect("應有 tools/call");
    assert_eq!(header_val(&last_call.headers, "Mcp-Param-Region"), Some("us-west1".to_string()));
}

#[tokio::test]
async fn second_mismatch_does_not_retry_again() {
    let stub = mismatch_always_server();
    let client = connect_to(&stub.url("/mcp")).await;
    let err = client.call_tool("echo", json!({"region": "us-west1"})).await.unwrap_err();
    let msg = format!("{:#}", err);
    assert!(msg.contains("-32020") || msg.contains("header mismatch"), "錯誤應回報：{msg}");
    let calls = stub.count_rpc("tools/call");
    assert_eq!(calls, 2, "第二次失敗時不應再重試：{calls}");
}
