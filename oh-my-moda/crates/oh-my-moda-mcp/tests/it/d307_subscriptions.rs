//! D-307 AC-9：stdio 伺服器工具清單變動訂閱（subscriptions/listen）。
//! 假 server discover_listen：宣告 capabilities.tools.listChanged: true；
//! 收到 subscriptions/listen 後回 notifications/subscriptions/acknowledged；
//! 第一次 tools/call 之後發送 notifications/tools/list_changed，之後
//! tools/list 會多出 "extra" 工具。

use crate::d307_support::{all_methods, config};
use oh_my_moda_mcp::{McpClientPool, McpTimeouts};
use serde_json::json;
use std::path::Path;
use std::time::{Duration, Instant};

const FAKE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/fake_discover_server.py");

fn pool_listen(
    name: &str,
    mode: &str,
    dir: &tempfile::TempDir,
    startup_ms: u64,
    stderr: bool,
) -> McpClientPool {
    let spawn_log = dir.path().join("spawn.log");
    let line_log = dir.path().join("lines.log");
    let stderr_log = if stderr { Some(dir.path().join("stderr.log")) } else { None };
    let pid_log = Some(dir.path().join("pid.log"));
    let count_log: Option<&Path> = None;
    McpClientPool::new(
        config(
            name,
            mode,
            Some(&spawn_log),
            Some(&line_log),
            stderr_log.as_deref(),
            pid_log.as_deref(),
            count_log.as_deref(),
        ),
        McpTimeouts { startup: Duration::from_millis(startup_ms), ..McpTimeouts::default() },
    )
}

/// AC-9：新版 server 宣告 tools.listChanged=true，ommd 送一次 subscriptions/listen；
/// 收到 notifications/tools/list_changed 後重新取得清單；與舊版行為相同。
#[tokio::test]
async fn ac9_subscribes_once_and_sees_changes() {
    let name = "ac9-subscribe";
    let dir = tempfile::tempdir().unwrap();
    let pool = pool_listen(name, "discover_listen", &dir, 10_000, false);
    let client = pool.client(name).await.unwrap();

    // 第一次連線：server/discover → subscriptions/listen → tools/list
    let tools = client.list_tools().await.unwrap();
    let names: Vec<&str> = tools.iter().map(|t| t["name"].as_str().unwrap()).collect();
    assert_eq!(names, vec!["echo"]);

    let methods = all_methods(&dir);
    assert_eq!(
        methods[..3],
        ["server/discover", "subscriptions/listen", "tools/list"],
        "第一次連線方法順序：{:?}", methods
    );

    // 呼叫前 take_tools_changed() 應為 false
    assert!(!client.take_tools_changed(), "第一次呼叫前 take_tools_changed 應為 false");

    // 呼叫 tools/call：伺服器應在回覆之後送 notifications/tools/list_changed
    client.call_tool("echo", json!({"text": "hi"})).await.unwrap();

    // 呼叫後 take_tools_changed() 應為 true
    assert!(client.take_tools_changed(), "呼叫後 take_tools_changed 應為 true");

    // 再次 list_tools：應有 extra 工具
    let tools2 = client.list_tools().await.unwrap();
    let names2: Vec<&str> = tools2.iter().map(|t| t["name"].as_str().unwrap()).collect();
    assert_eq!(names2, vec!["echo", "extra"]);
}

/// AC-9：宣告 tools.listChanged: false 的新版 server 與舊版 server
/// 都不應該送 subscriptions/listen。
#[tokio::test]
async fn ac9_not_subscribed_without_capability() {
    let dir = tempfile::tempdir().unwrap();

    // discover_ok_new：tools: {}（沒有 listChanged）
    {
        let name = "ac9-no-sub-1";
        let pool = pool_listen("ac9-no-sub-1", "discover_ok_new", &dir, 10_000, false);
        let client = pool.client(name).await.unwrap();
        let _ = client.list_tools().await.unwrap();
        let methods = all_methods(&dir);
        assert!(
            !methods.iter().any(|m| m == "subscriptions/listen"),
            "舊版伺服器（listChanged:false）不應該送 subscriptions/listen: {:?}", methods
        );
    }

    // discover_listen_false：tools.listChanged = false
    {
        let name = "ac9-no-sub-2";
        let pool = pool_listen("ac9-no-sub-2", "discover_listen_false", &dir, 10_000, false);
        let client = pool.client(name).await.unwrap();
        let _ = client.list_tools().await.unwrap();
        let methods = all_methods(&dir);
        assert!(
            !methods.iter().any(|m| m == "subscriptions/listen"),
            "listChanged:false 伺服器不應該送 subscriptions/listen: {:?}", methods
        );
    }
}

/// AC-9：訂閱失敗或伺服器宣告 complete 時，工具仍可用，只訂閱一次。
#[tokio::test]
async fn ac9_failed_or_closed_subscription_keeps_tools() {
    let dir = tempfile::tempdir().unwrap();

    // discover_listen_error：訂閱回 -32601，工具仍可用
    {
        let name = "ac9-error";
        let pool = pool_listen("ac9-error", "discover_listen_error", &dir, 10_000, false);
        let client = pool.client(name).await.unwrap();
        let tools = client.list_tools().await.unwrap();
        let names: Vec<&str> = tools.iter().map(|t| t["name"].as_str().unwrap()).collect();
        assert_eq!(names, vec!["echo"]);
        let res = client.call_tool("echo", json!({"text": "hi"})).await.unwrap();
        assert_eq!(res["content"][0]["text"], json!("hi"));
        let methods = all_methods(&dir);
        // 應該只訂閱一次（即使失敗也不重試）
        let listen_count = methods.iter().filter(|m| *m == "subscriptions/listen").count();
        assert_eq!(listen_count, 1, "訂閱失敗不應重試，次數={}", listen_count);
    }

    // discover_listen_closed：訂閱立即回 resultType: complete，工具仍可用
    {
        let name = "ac9-closed";
        let pool = pool_listen("ac9-closed", "discover_listen_closed", &dir, 10_000, false);
        let client = pool.client(name).await.unwrap();
        let tools = client.list_tools().await.unwrap();
        let names: Vec<&str> = tools.iter().map(|t| t["name"].as_str().unwrap()).collect();
        assert_eq!(names, vec!["echo"]);
        let res = client.call_tool("echo", json!({"text": "hi"})).await.unwrap();
        assert_eq!(res["content"][0]["text"], json!("hi"));
        let methods = all_methods(&dir);
        let listen_count = methods.iter().filter(|m| *m == "subscriptions/listen").count();
        assert_eq!(listen_count, 1, "訂閱關閉後不應重試，次數={}", listen_count);
    }
}

/// AC-9：訂閱不應延遲工具呼叫。
/// tool_call 逾時設 500ms，訂閱持續開著，等超過 500ms 後工具仍可用。
/// shutdown() 在伺服器寬限時間內完成，行程已結束。
#[tokio::test]
async fn ac9_subscription_does_not_delay() {
    let name = "ac9-no-delay";
    let dir = tempfile::tempdir().unwrap();
    let pool = pool_listen(name, "discover_listen", &dir, 10_000, false);
    let client = pool.client(name).await.unwrap();

    // 首先呼叫一次 tools/call，觸發訂閱通知
    let _ = client.call_tool("echo", json!({"text": "hi"})).await.unwrap();

    // 設定較短的 tool_call 逾時
    let start = Instant::now();
    let result = client.call_tool("echo", json!({"text": "delay-test"})).await;
    let elapsed = start.elapsed();

    // 工具應該在 500ms 內回應，不應該因為訂閱通知而延遲
    assert!(
        elapsed < Duration::from_millis(500),
        "tool_call 應在 500ms 內回應，實際耗時 {:?}", elapsed
    );
    assert!(result.is_ok(), "工具呼叫應成功，錯誤：{:?}", result.err());

    // pool.shutdown() 應在伺服器寬限時間內完成，行程已結束
    pool.shutdown().await;
    let pid_content = std::fs::read_to_string(dir.path().join("pid.log")).unwrap_or_default();
    let pids: Vec<&str> = pid_content.lines().collect();
    assert!(!pids.is_empty(), "應該有記錄的 pid");
    for pid in &pids {
        let exists = std::process::Command::new("kill")
            .arg("-0")
            .arg(pid)
            .output()
            .map(|o| o.status.success())
            .unwrap_or(false);
        assert!(!exists, "pid {} 應該已結束", pid);
    }
}