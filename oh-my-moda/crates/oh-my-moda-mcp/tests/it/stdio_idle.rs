//! SA-420：stdio `tools/call` 的閒置上限。

use crate::stdio_cancel::{cancellations, received, wait_for, SERVER};
use oh_my_moda_config::mcp::McpConfig;
use oh_my_moda_mcp::{McpClientPool, McpTimeouts};
use serde_json::{json, Value};
use std::path::Path;
use std::time::{Duration, Instant};

/// 閒置上限 1 秒、總時限 30 秒；`extra` 併入伺服器設定。
fn pool(log: &Path, extra: Value) -> McpClientPool {
    let mut server = json!({"command": "python3", "args": ["-I", SERVER, log]});
    server.as_object_mut().unwrap().extend(extra.as_object().unwrap().clone());
    let timeouts = McpTimeouts {
        startup: Duration::from_secs(10),
        request: Duration::from_secs(30),
        tool_call: Duration::from_secs(30),
        stdio_idle: Some(Duration::from_secs(1)),
        ..McpTimeouts::default()
    };
    McpClientPool::new(McpConfig::from_str(&json!({"mcpServers": {"t": server}}).to_string()).unwrap(), timeouts)
}

#[tokio::test]
async fn silent_call_is_aborted_and_cancelled() {
    let dir = tempfile::tempdir().unwrap();
    let log = dir.path().join("log");
    let pool = pool(&log, json!({}));
    let error = pool.client("t").await.unwrap().call_tool("hang", json!({})).await.unwrap_err();
    assert!(format!("{error:#}").contains("sent no response or progress for 1000 ms"), "{error:#}");
    wait_for(&log, "notifications/cancelled").await;
    assert_eq!(cancellations(&pool, &log).await.len(), 1);
}

/// 對照：持續有訊息時，超過閒置上限的呼叫照樣完成。
#[tokio::test]
async fn progress_keeps_the_call_alive() {
    let dir = tempfile::tempdir().unwrap();
    let log = dir.path().join("log");
    let pool = pool(&log, json!({}));
    pool.client("t").await.unwrap().call_tool("progress", json!({})).await.unwrap();
    assert!(received(&log, "notifications/cancelled").is_empty());
}

#[tokio::test]
async fn longer_server_timeout_replaces_the_idle_limit() {
    let dir = tempfile::tempdir().unwrap();
    let log = dir.path().join("log");
    let pool = pool(&log, json!({"timeout": 3000}));
    let client = pool.client("t").await.unwrap();
    let started = Instant::now();
    client.call_tool("hang", json!({})).await.unwrap_err();
    assert!(started.elapsed() >= Duration::from_millis(2_500), "{:?}", started.elapsed());
}

#[test]
fn stdio_idle_limit_is_read_from_the_environment() {
    let read = |value: Option<&str>| {
        let timeouts = McpTimeouts::from_lookup(|k| value.filter(|_| k == "CLAUDE_CODE_MCP_TOOL_IDLE_TIMEOUT").map(String::from));
        (timeouts.stdio_idle, timeouts.idle)
    };
    let secs = |s| Some(Duration::from_secs(s));
    assert_eq!(read(None), (secs(1_800), secs(300)));
    assert_eq!(read(Some("2000")), (secs(2), secs(2)));
    assert_eq!(read(Some("0")), (None, None));
}

/// 只縮短閒置上限與一般請求上限；`tools/call` 總時限保持預設。
fn default_total(log: &Path) -> McpClientPool {
    let server = json!({"command": "python3", "args": ["-I", SERVER, log]});
    let timeouts = McpTimeouts {
        request: Duration::from_secs(2),
        stdio_idle: Some(Duration::from_secs(1)),
        ..McpTimeouts::default()
    };
    McpClientPool::new(McpConfig::from_str(&json!({"mcpServers": {"t": server}}).to_string()).unwrap(), timeouts)
}

#[tokio::test]
async fn default_total_limit_leaves_the_idle_limit_in_charge() {
    let dir = tempfile::tempdir().unwrap();
    let client = default_total(&dir.path().join("log")).client("t").await.unwrap();
    client.call_tool("progress", json!({})).await.expect("有進度");
    let error = client.call_tool("hang", json!({})).await.unwrap_err();
    assert!(format!("{error:#}").contains("sent no response or progress for 1000 ms"), "{error:#}");
}

/// `tools/call` 的長總時限不套用到其他請求。
#[tokio::test]
async fn silent_resource_list_keeps_the_request_limit() {
    let dir = tempfile::tempdir().unwrap();
    let client = default_total(&dir.path().join("log")).client("t").await.unwrap();
    let error = client.list_resources().await.unwrap_err();
    assert!(format!("{error:#}").contains("timed out after 2000 ms"), "{error:#}");
}
