//! D-098（REQ-261 FR-261-08）：`offers_events` 與 `list_events`。
//!
//! 「沒有送出 `events/list`」的情境都以 `lists_every_page` 為對照（只差伺服器的行為）。

use super::sa359_stream_stub::{StreamReq, StreamResp, StreamStub};
use oh_my_moda_config::mcp::McpConfig;
use oh_my_moda_mcp::{McpClient, McpTimeouts};
use serde_json::{json, Value};
use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

const SERVER: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/d098_events_server.py");

fn timeouts() -> McpTimeouts {
    McpTimeouts { startup: Duration::from_secs(10), request: Duration::from_secs(10), tool_call: Duration::from_secs(10), idle: None, stdio_idle: None }
}

async fn connect(entry: Value) -> McpClient {
    let config = McpConfig::from_str(&json!({"mcpServers": {"ev": entry}}).to_string()).unwrap();
    McpClient::connect("ev", config.server("ev").unwrap(), timeouts(), None).await.expect("連線")
}

async fn stdio(mode: &str, log: &Path) -> McpClient {
    connect(json!({"command": "python3", "args": ["-I", SERVER, mode, log.to_str().unwrap()], "env": {}})).await
}

/// 伺服器收到的 `events/*` 請求；紀錄中一定有其他請求，證明紀錄有寫入。
fn event_requests(log: &Path) -> Vec<Value> {
    let lines = std::fs::read_to_string(log).expect("伺服器的紀錄檔");
    let all: Vec<Value> = lines.lines().map(|l| serde_json::from_str(l).unwrap()).collect();
    assert!(!all.is_empty(), "伺服器沒有收到任何請求");
    all.into_iter().filter(|r| r["method"].as_str().is_some_and(|m| m.starts_with("events/"))).collect()
}

fn names(events: &[Value]) -> Vec<&str> {
    events.iter().map(|e| e["name"].as_str().unwrap()).collect()
}

#[tokio::test]
async fn d098_lists_every_page() {
    let dir = tempfile::tempdir().unwrap();
    let log = dir.path().join("log");
    let client = stdio("two_pages", &log).await;
    assert!(client.offers_events());
    assert!(event_requests(&log).is_empty(), "連線時不查詢事件");
    let events = client.list_events().await.expect("列出事件");
    assert_eq!(names(&events), ["build.finished", "deploy.started"]);
    let requests = event_requests(&log);
    assert_eq!(requests.len(), 2, "{requests:?}");
    assert!(requests.iter().all(|r| r["method"] == "events/list"), "{requests:?}");
    assert!(requests[0]["params"].get("cursor").is_none(), "{requests:?}");
    assert_eq!(requests[1]["params"]["cursor"], "page-2");
    for request in &requests {
        assert!(request["params"]["_meta"].is_object(), "新版請求都有 _meta：{request}");
    }
}

/// 沒有宣告的伺服器與舊版連線都不會收到 `events/*`；舊版即使列出同一個擴充名稱也一樣。
#[tokio::test]
async fn d098_undeclared_and_old_servers_are_not_asked() {
    for mode in ["no_ext", "old"] {
        let dir = tempfile::tempdir().unwrap();
        let log = dir.path().join("log");
        let client = stdio(mode, &log).await;
        assert!(!client.offers_events(), "{mode}");
        assert!(client.list_events().await.expect("空清單").is_empty(), "{mode}");
        assert!(event_requests(&log).is_empty(), "{mode}");
    }
}

#[tokio::test]
async fn d098_server_error_is_reported() {
    let dir = tempfile::tempdir().unwrap();
    let log = dir.path().join("log");
    let client = stdio("events_error", &log).await;
    assert!(client.offers_events());
    let error = client.list_events().await.expect_err("events/list 失敗");
    assert!(format!("{error:#}").contains("Method not found"), "{error:#}");
    assert_eq!(event_requests(&log).len(), 1);
}

#[tokio::test]
async fn d098_http_sends_the_method_header() {
    let stub: Arc<_> = StreamStub::start(|req: &StreamReq| {
        let result = match req.rpc_method().as_str() {
            "server/discover" => json!({
                "supportedVersions": ["2026-07-28"],
                "capabilities": {"extensions": {"io.modelcontextprotocol/events": {}}},
            }),
            "events/list" => json!({"events": [{"name": "build.finished"}]}),
            _ => json!({}),
        };
        StreamResp::Plain {
            status: 200,
            content_type: "application/json",
            body: json!({"jsonrpc": "2.0", "id": req.rpc()["id"], "result": result}).to_string(),
            extra: vec![],
        }
    })
    .into();
    let client = connect(json!({"type": "http", "url": stub.url("/mcp")})).await;
    assert!(client.offers_events());
    assert_eq!(names(&client.list_events().await.expect("列出事件")), ["build.finished"]);
    let seen = stub.seen();
    let headers: Vec<_> = seen.iter().filter(|r| r.method != "GET" && r.rpc_method() == "events/list").map(|r| r.header("Mcp-Method")).collect();
    assert_eq!(headers.len(), 1);
    assert_eq!(headers[0].as_deref(), Some("events/list"));
}
