//! SA-420：伺服器暫時不讀 stdin、寫入停在一半時，呼叫被丟棄或連線關閉。

use crate::stdio_cancel::{cancellations, received, wait_for, SERVER};
use oh_my_moda_config::mcp::McpConfig;
use oh_my_moda_mcp::{McpClientPool, McpTimeouts};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::time::Duration;

/// 遠大於管線緩衝區。
const BIG: usize = 2 * 1024 * 1024;

fn pool(log: &Path) -> McpClientPool {
    let config = json!({"mcpServers": {"t": {"command": "python3", "args": ["-I", SERVER, log]}}});
    let timeouts = McpTimeouts { startup: Duration::from_secs(10), request: Duration::from_secs(30), tool_call: Duration::from_secs(30), ..McpTimeouts::default() };
    McpClientPool::new(McpConfig::from_str(&config.to_string()).unwrap(), timeouts)
}

fn big() -> Value {
    json!({"text": "x".repeat(BIG)})
}

fn gate(log: &Path) -> PathBuf {
    PathBuf::from(format!("{}.gate", log.display()))
}

/// 伺服器收到的大型呼叫（完整的一行才解析得出來）。
fn big_call(log: &Path) -> Value {
    let calls = received(log, "tools/call");
    let found = calls.into_iter().find(|c| c["params"]["arguments"]["text"].as_str().is_some_and(|t| t.len() == BIG));
    found.expect("伺服器沒有收到完整的大型呼叫")
}

#[tokio::test]
async fn dropped_during_a_blocked_write_keeps_the_line_whole() {
    let dir = tempfile::tempdir().unwrap();
    let log = dir.path().join("log");
    let pool = pool(&log);
    let client = pool.client("t").await.unwrap();
    client.call_tool("pause", json!({})).await.unwrap();
    tokio::time::timeout(Duration::from_millis(500), client.call_tool("echo", big())).await.unwrap_err();
    std::fs::write(gate(&log), "").unwrap();
    wait_for(&log, "notifications/cancelled").await;
    let cancelled = cancellations(&pool, &log).await;
    assert_eq!(cancelled.len(), 1);
    assert_eq!(cancelled[0]["params"]["requestId"], big_call(&log)["id"]);
}

/// 對照：不丟棄時呼叫成功，沒有取消。
#[tokio::test]
async fn blocked_write_that_is_not_dropped_is_not_cancelled() {
    let dir = tempfile::tempdir().unwrap();
    let log = dir.path().join("log");
    let pool = pool(&log);
    let client = pool.client("t").await.unwrap();
    client.call_tool("pause", json!({})).await.unwrap();
    let open = async {
        tokio::time::sleep(Duration::from_millis(500)).await;
        std::fs::write(gate(&log), "").unwrap();
    };
    let (result, ()) = tokio::join!(client.call_tool("echo", big()), open);
    result.unwrap();
    assert!(cancellations(&pool, &log).await.is_empty());
}

#[tokio::test]
async fn shutdown_does_not_hang_on_a_blocked_write() {
    let dir = tempfile::tempdir().unwrap();
    let log = dir.path().join("log");
    let pool = pool(&log);
    let client = pool.client("t").await.unwrap();
    client.call_tool("pause", json!({})).await.unwrap();
    let close = async {
        tokio::time::sleep(Duration::from_millis(500)).await;
        client.shutdown().await;
    };
    let both = async { tokio::join!(client.call_tool("echo", big()), close) };
    let (result, ()) = tokio::time::timeout(Duration::from_secs(15), both).await.expect("關閉卡住");
    result.unwrap_err();
}
