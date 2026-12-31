//! SA-420：stdio 呼叫逾時或被丟棄時送 `notifications/cancelled`。以伺服器收到的訊息判斷。

use oh_my_moda_config::mcp::McpConfig;
use oh_my_moda_mcp::{McpClientPool, McpTimeouts};
use serde_json::{json, Value};
use std::path::Path;
use std::time::Duration;

pub(crate) const SERVER: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/logging_mcp_server.py");

fn pool(log: &Path, request: Duration) -> McpClientPool {
    let config = json!({"mcpServers": {"t": {"command": "python3", "args": ["-I", SERVER, log]}}});
    let timeouts = McpTimeouts { startup: Duration::from_secs(10), request, tool_call: request, ..McpTimeouts::default() };
    McpClientPool::new(McpConfig::from_str(&config.to_string()).unwrap(), timeouts)
}

pub(crate) fn received(log: &Path, method: &str) -> Vec<Value> {
    let text = std::fs::read_to_string(log).unwrap_or_default();
    let messages = text.lines().filter_map(|l| serde_json::from_str::<Value>(l).ok());
    messages.filter(|m| m["method"] == method).collect()
}

pub(crate) async fn wait_for(log: &Path, method: &str) {
    for _ in 0..500 {
        if !received(log, method).is_empty() {
            return;
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    panic!("伺服器沒有收到 {method}：{}", std::fs::read_to_string(log).unwrap_or_default());
}

/// 等一次往返，確定之前送出的訊息都到了，再回傳收到的取消。
pub(crate) async fn cancellations(pool: &McpClientPool, log: &Path) -> Vec<Value> {
    pool.client("t").await.unwrap().call_tool("echo", json!({})).await.unwrap();
    received(log, "notifications/cancelled")
}

fn assert_one_for_the_hung_call(cancelled: &[Value], log: &Path) {
    let calls = received(log, "tools/call");
    let hung = calls.iter().find(|c| c["params"]["name"] == "hang").unwrap();
    assert_eq!(cancelled.len(), 1, "{cancelled:?}");
    assert_eq!(cancelled[0]["params"]["requestId"], hung["id"]);
}

#[tokio::test]
async fn timed_out_call_is_cancelled_once() {
    let dir = tempfile::tempdir().unwrap();
    let log = dir.path().join("log");
    let pool = pool(&log, Duration::from_millis(1_000));
    pool.client("t").await.unwrap().call_tool("hang", json!({})).await.unwrap_err();
    wait_for(&log, "notifications/cancelled").await;
    assert_one_for_the_hung_call(&cancellations(&pool, &log).await, &log);
}

#[tokio::test]
async fn dropped_call_is_cancelled_once() {
    let dir = tempfile::tempdir().unwrap();
    let log = dir.path().join("log");
    let pool = pool(&log, Duration::from_secs(30));
    let client = pool.client("t").await.unwrap();
    let call = client.call_tool("hang", json!({}));
    tokio::time::timeout(Duration::from_millis(500), call).await.unwrap_err();
    wait_for(&log, "notifications/cancelled").await;
    assert_one_for_the_hung_call(&cancellations(&pool, &log).await, &log);
}

#[tokio::test]
async fn completed_call_is_not_cancelled() {
    let dir = tempfile::tempdir().unwrap();
    let log = dir.path().join("log");
    let pool = pool(&log, Duration::from_secs(10));
    pool.client("t").await.unwrap().call_tool("echo", json!({})).await.unwrap();
    assert!(cancellations(&pool, &log).await.is_empty());
}

#[tokio::test]
async fn closed_connection_is_not_cancelled() {
    let dir = tempfile::tempdir().unwrap();
    let log = dir.path().join("log");
    let pool = pool(&log, Duration::from_secs(30));
    let client = pool.client("t").await.unwrap();
    let call = client.call_tool("hang", json!({}));
    let close = async {
        wait_for(&log, "tools/call").await;
        client.shutdown().await;
    };
    let (result, ()) = tokio::join!(call, close);
    result.unwrap_err();
    assert!(received(&log, "notifications/cancelled").is_empty());
}
