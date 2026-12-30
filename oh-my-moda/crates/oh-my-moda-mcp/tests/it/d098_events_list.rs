//! D-098 第 7 點：mcp crate 的 `offers_events()` 與 `list_events()`（stdio + HTTP）。
//! 每個「沒有」的斷言都有只變一個條件的對照組。

use oh_my_moda_config::mcp::McpConfig;
use oh_my_moda_mcp::{McpClientPool, McpTimeouts};
use serde_json::{json, Value};
use std::path::Path;
use std::time::Duration;

const FAKE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/d098_events_server.py");
const LOG_KEY: &str = "D098_LOG";

fn config(name: &str, mode: &str, dir: &tempfile::TempDir) -> McpConfig {
    let log = dir.path().join(format!("{name}.log"));
    let mut env = serde_json::Map::new();
    env.insert(LOG_KEY.into(), json!(log.to_str().unwrap()));
    McpConfig::from_str(
        &json!({"mcpServers": {name: {"command": "python3", "args": ["-I", FAKE, mode], "env": env}}}).to_string(),
    )
    .unwrap()
}

fn timeouts() -> McpTimeouts {
    McpTimeouts {
        startup: Duration::from_millis(10_000),
        request: Duration::from_millis(10_000),
        ..McpTimeouts::default()
    }
}

fn pool(name: &str, mode: &str, dir: &tempfile::TempDir) -> McpClientPool {
    McpClientPool::new(config(name, mode, dir), timeouts())
}

/// 讀取假伺服器紀錄檔，回傳每一行解析後的 JSON 值。
fn received(dir: &tempfile::TempDir, name: &str) -> Vec<Value> {
    let content = std::fs::read_to_string(dir.path().join(format!("{name}.log"))).unwrap_or_default();
    content
        .lines()
        .filter_map(|l| serde_json::from_str::<Value>(l).ok())
        .collect()
}

/// 收到的 `events/list` 請求（連 params）。
fn list_requests(dir: &tempfile::TempDir, name: &str) -> Vec<Value> {
    received(dir, name)
        .into_iter()
        .filter(|v| v["method"] == "events/list")
        .collect()
}

/// 7-1：新版並宣告事件：兩頁各一個事件；第二頁用第一頁的 nextCursor；兩個請求都有 `_meta`。
#[tokio::test]
async fn new_server_declares_events_returns_two_pages() {
    let dir = tempfile::tempdir().unwrap();
    let pool = pool("d098-pages", "two_pages", &dir);
    let client = pool.client("d098-pages").await.expect("connect");
    let events = client.list_events().await.expect("list_events 成功");
    assert_eq!(
        events.iter().map(|e| e["name"].as_str().unwrap()).collect::<Vec<_>>(),
        vec!["build.finished", "webhook.only", "deploy.started"],
        "{events:?}"
    );
    let reqs = list_requests(&dir, "d098-pages");
    assert_eq!(reqs.len(), 2, "兩頁都要請求 events/list");
    assert_eq!(reqs[1]["params"]["cursor"], "c2", "第二頁以第一頁的 nextCursor 做為 cursor");
    for r in reqs {
        assert!(
            r["params"]["_meta"].is_object(),
            "events/list 請求必須帶 _meta 三欄，got {:?}",
            r
        );
    }
}

/// 7-2：新版但沒有宣告事件擴充 → 空清單，紀錄中沒有 events/list。
#[tokio::test]
async fn new_server_without_extension_returns_empty() {
    let dir = tempfile::tempdir().unwrap();
    let pool = pool("d098-noext", "no_ext", &dir);
    let client = pool.client("d098-noext").await.expect("connect");
    assert!(!client.offers_events(), "沒宣告擴充時 offers_events() 應為假");
    let events = client.list_events().await.expect("list_events 成功");
    assert!(events.is_empty(), "{events:?}");
    assert!(list_requests(&dir, "d098-noext").is_empty(), "不應送 events/list");
}

/// 7-3：舊版（server/discover 回 -32601，initialize capabilities.extensions 仍含事件名稱）
/// → offers_events() 為假，沒有 events/list。
#[tokio::test]
async fn old_server_does_not_offer_events() {
    let dir = tempfile::tempdir().unwrap();
    let pool = pool("d098-old", "old", &dir);
    let client = pool.client("d098-old").await.expect("connect");
    assert!(!client.offers_events(), "舊版連線一律視為不提供事件");
    let events = client.list_events().await.expect("list_events 成功");
    assert!(events.is_empty());
    assert!(list_requests(&dir, "d098-old").is_empty());
}

/// 7-4：宣告了但 events/list 回 -32601 → list_events 是錯誤。
#[tokio::test]
async fn declared_but_events_list_fails_is_error() {
    let dir = tempfile::tempdir().unwrap();
    let pool = pool("d098-error", "events_error", &dir);
    let client = pool.client("d098-error").await.expect("connect");
    assert!(client.offers_events());
    let err = client.list_events().await.err().expect("events/list 失敗應回錯誤");
    let msg = format!("{err:#}");
    assert!(msg.contains("-32601") || msg.contains("Method not found"), "unexpected: {msg}");
}

/// 7-5（HTTP）：請求標頭 Mcp-Method 是 events/list，回一個事件 → 取得一個。
#[tokio::test]
async fn http_server_returns_one_event() {
    use super::sa359_stream_stub::{StreamResp, StreamStub};
    use oh_my_moda_mcp::McpClient;

    let stub = StreamStub::start(move |req| {
        if req.rpc_method() == "events/list" && req.header("Mcp-Method").is_some() {
            StreamResp::Plain {
                status: 200,
                content_type: "application/json",
                body: json!({"jsonrpc": "2.0", "id": req.rpc()["id"], "result": {
                    "resultType": "complete",
                    "events": [{
                        "name": "build.finished",
                        "description": "build finished",
                        "inputSchema": {"type": "object"},
                        "payloadSchema": {"type": "object"},
                    }],
                }}).to_string(),
                extra: vec![],
            }
        } else {
            StreamResp::Plain {
                status: 400,
                content_type: "application/json",
                body: json!({"jsonrpc": "2.0", "id": req.rpc()["id"], "error": {"code": -32601, "message": "not found"}}).to_string(),
                extra: vec![],
            }
        }
    });

    let entry = json!({"type": "http", "url": stub.url("/mcp")});
    let config = McpConfig::from_str(&json!({"mcpServers": {"web": entry}}).to_string()).unwrap();
    let client = McpClient::connect("web", config.server("web").unwrap(), timeouts(), None)
        .await
        .expect("connect");
    assert!(client.offers_events());
    let events = client.list_events().await.expect("list_events 成功");
    assert_eq!(events.len(), 1, "{events:?}");
    assert_eq!(events[0]["name"], "build.finished");
}
