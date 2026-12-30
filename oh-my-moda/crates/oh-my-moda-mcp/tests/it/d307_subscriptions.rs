//! D-307 AC-9：新版 stdio 伺服器的工具清單變動訂閱（`subscriptions/listen`）。
//!
//! 假 server 在第一次 `tools/call` 的回覆**之後**才送 `notifications/tools/list_changed`，
//! 所以變動要輪詢，不能只查一次。每個情境用自己的目錄，紀錄才不會混在一起。

use crate::d307_support::{all_lines, all_methods, pool, pool_with_request_timeout};
use oh_my_moda_mcp::McpClient;
use serde_json::{json, Value};
use std::time::Duration;

const META_KEYS: [&str; 3] = [
    "io.modelcontextprotocol/protocolVersion",
    "io.modelcontextprotocol/clientCapabilities",
    "io.modelcontextprotocol/clientInfo",
];

async fn tool_names(client: &McpClient) -> Vec<String> {
    let tools = client.list_tools().await.unwrap();
    tools.iter().map(|t| t["name"].as_str().unwrap().to_string()).collect()
}

async fn echo(client: &McpClient, text: &str) {
    let result = client.call_tool("echo", json!({"text": text})).await.unwrap();
    assert_eq!(result["content"][0]["text"], json!(text));
}

/// 等到清單變動；上限 5 秒。
async fn wait_for_change(client: &McpClient) -> bool {
    for _ in 0..250 {
        if client.take_tools_changed() {
            return true;
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    false
}

/// 假 server 收到的訂閱請求。
fn listens(dir: &tempfile::TempDir) -> Vec<Value> {
    all_lines(dir)
        .iter()
        .filter_map(|line| serde_json::from_str::<Value>(line).ok())
        .filter(|message| message["method"] == "subscriptions/listen")
        .collect()
}

#[tokio::test]
async fn ac9_subscribes_once_and_sees_changes() {
    let dir = tempfile::tempdir().unwrap();
    let pool = pool("ac9-subscribe", "discover_listen", &dir, 10_000, false, false);
    let client = pool.client("ac9-subscribe").await.unwrap();
    assert_eq!(tool_names(&client).await, ["echo"]);
    assert_eq!(all_methods(&dir), ["server/discover", "subscriptions/listen", "tools/list"]);
    assert!(!client.take_tools_changed(), "呼叫工具前清單沒有變動");

    echo(&client, "hi").await;
    assert!(wait_for_change(&client).await, "呼叫工具後應收到清單變動");
    assert_eq!(tool_names(&client).await, ["echo", "extra"]);

    let listens = listens(&dir);
    assert_eq!(listens.len(), 1, "{listens:?}");
    assert!(!listens[0]["id"].is_null(), "訂閱是請求，要有 id：{}", listens[0]);
    let params = &listens[0]["params"];
    assert_eq!(params["notifications"], json!({"toolsListChanged": true}));
    for key in META_KEYS {
        assert!(!params["_meta"][key].is_null(), "缺少 {key}：{params}");
    }
}

/// 對照：[`ac9_subscribes_once_and_sees_changes`] 只差伺服器宣告 `listChanged: true`，就會訂閱。
#[tokio::test]
async fn ac9_not_subscribed_without_capability() {
    // 新版沒有宣告、新版宣告 false、舊版。
    for mode in ["discover_ok_new", "discover_listen_false", "discover_err_method"] {
        let dir = tempfile::tempdir().unwrap();
        let pool = pool("ac9-none", mode, &dir, 10_000, false, false);
        let client = pool.client("ac9-none").await.unwrap();
        assert_eq!(tool_names(&client).await, ["echo"], "{mode}");
        echo(&client, "hi").await;
        assert!(listens(&dir).is_empty(), "{mode}：{:?}", all_methods(&dir));
    }
}

/// 伺服器拒絕訂閱，或立即結束訂閱：工具照常可用，也不重新訂閱。
#[tokio::test]
async fn ac9_failed_or_closed_subscription_keeps_tools() {
    for mode in ["discover_listen_error", "discover_listen_closed"] {
        let dir = tempfile::tempdir().unwrap();
        let pool = pool("ac9-ended", mode, &dir, 10_000, false, false);
        let client = pool.client("ac9-ended").await.unwrap();
        assert_eq!(tool_names(&client).await, ["echo"], "{mode}");
        echo(&client, "one").await;
        echo(&client, "two").await;
        assert_eq!(listens(&dir).len(), 1, "{mode}：{:?}", all_methods(&dir));
    }
}

/// 訂閱一直沒有回應，不受 `MCP_TOOL_TIMEOUT` 限制，也不影響之後的呼叫與關閉。
#[cfg(target_os = "linux")]
#[tokio::test]
async fn ac9_subscription_does_not_delay() {
    let dir = tempfile::tempdir().unwrap();
    let pool = pool_with_request_timeout("ac9-open", "discover_listen", &dir, 10_000, false, false, 500);
    let client = pool.client("ac9-open").await.unwrap();
    assert_eq!(tool_names(&client).await, ["echo"]);
    assert_eq!(listens(&dir).len(), 1, "訂閱要持續開著");

    // 超過 500ms 的呼叫逾時後，連線仍可用，變動通知也收得到。
    tokio::time::sleep(Duration::from_millis(800)).await;
    echo(&client, "after").await;
    assert!(wait_for_change(&client).await, "超過逾時後仍應收到清單變動");

    let pids = std::fs::read_to_string(dir.path().join("pid.log")).unwrap();
    let pids: Vec<&str> = pids.lines().collect();
    assert_eq!(pids.len(), 1, "不應重新啟動伺服器：{pids:?}");
    assert!(alive(pids[0]), "對照：關閉前行程存在");
    tokio::time::timeout(Duration::from_secs(10), pool.shutdown()).await.expect("關閉不應等待訂閱");
    assert!(!alive(pids[0]), "關閉後行程應已結束");
}

/// `/proc/<pid>/stat` 不存在或狀態為 `Z` 才算結束。
#[cfg(target_os = "linux")]
fn alive(pid: &str) -> bool {
    std::fs::read_to_string(format!("/proc/{pid}/stat")).is_ok_and(|stat| stat.split_whitespace().nth(2) != Some("Z"))
}
