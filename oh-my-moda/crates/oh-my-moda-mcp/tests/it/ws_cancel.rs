//! SA-420：WebSocket 呼叫逾時、閒置或被丟棄時送 `notifications/cancelled`。

use crate::d087_support::{Mode, Seen, Stub};
use oh_my_moda_config::mcp::McpConfig;
use oh_my_moda_mcp::{McpClient, McpTimeouts};
use serde_json::{json, Value};
use std::time::Duration;

async fn connect(stub: &Stub, request: Duration, idle: Option<Duration>) -> McpClient {
    let config = json!({"mcpServers": {"w": {"type": "ws", "url": stub.url()}}});
    let config = McpConfig::from_str(&config.to_string()).unwrap();
    let timeouts = McpTimeouts { startup: Duration::from_secs(30), request, tool_call: request, idle, stdio_idle: None };
    McpClient::connect("w", config.server("w").unwrap(), timeouts, None).await.expect("connect")
}

/// 等一次往返後回傳伺服器收到的（取消的 `requestId`, `stall` 呼叫的 `id`）。
async fn cancelled_and_stalled(client: &McpClient, stub: &Stub) -> (Vec<Value>, Vec<Value>) {
    client.call_tool("echo", json!({})).await.unwrap();
    let rpc: Vec<Value> = stub.seen().into_iter().filter_map(|s| if let Seen::Rpc(v) = s { Some(v) } else { None }).collect();
    let cancelled = rpc.iter().filter(|m| m["method"] == "notifications/cancelled");
    let stalled = rpc.iter().filter(|m| m["params"]["name"] == "stall");
    (cancelled.map(|m| m["params"]["requestId"].clone()).collect(), stalled.map(|m| m["id"].clone()).collect())
}

#[tokio::test(flavor = "multi_thread")]
async fn dropped_call_is_cancelled_once() {
    let stub = Stub::start(Mode::Normal);
    let client = connect(&stub, Duration::from_secs(30), None).await;
    tokio::time::timeout(Duration::from_millis(500), client.call_tool("stall", json!({}))).await.unwrap_err();
    let (cancelled, stalled) = cancelled_and_stalled(&client, &stub).await;
    assert_eq!((cancelled.len(), &cancelled), (1, &stalled));
}

#[tokio::test(flavor = "multi_thread")]
async fn timed_out_and_idle_calls_are_cancelled_once() {
    for (request, idle, expected) in [
        (Duration::from_secs(1), None, "timed out after 1000 ms"),
        (Duration::from_secs(30), Some(Duration::from_secs(1)), "sent no response or progress for 1000 ms"),
    ] {
        let stub = Stub::start(Mode::Normal);
        let client = connect(&stub, request, idle).await;
        let error = client.call_tool("stall", json!({})).await.unwrap_err();
        assert!(format!("{error:#}").contains(expected), "{error:#}");
        let (cancelled, stalled) = cancelled_and_stalled(&client, &stub).await;
        assert_eq!((cancelled.len(), &cancelled), (1, &stalled), "{expected}");
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn completed_call_is_not_cancelled() {
    let stub = Stub::start(Mode::Normal);
    let client = connect(&stub, Duration::from_secs(30), Some(Duration::from_secs(10))).await;
    assert!(cancelled_and_stalled(&client, &stub).await.0.is_empty());
}

/// 沒有設定總時限（預設 100,000,000 毫秒）時由閒置上限中止；持續有進度的呼叫超過閒置上限仍完成。
#[tokio::test(flavor = "multi_thread")]
async fn default_total_limit_leaves_the_idle_limit_in_charge() {
    let stub = Stub::start(Mode::Normal);
    let config = json!({"mcpServers": {"w": {"type": "ws", "url": stub.url()}}});
    let config = McpConfig::from_str(&config.to_string()).unwrap();
    let timeouts = McpTimeouts { idle: Some(Duration::from_secs(1)), ..McpTimeouts::default() };
    let client = McpClient::connect("w", config.server("w").unwrap(), timeouts, None).await.expect("connect");
    client.call_tool("progress", json!({})).await.expect("有進度");
    let error = client.call_tool("stall", json!({})).await.unwrap_err();
    assert!(format!("{error:#}").contains("sent no response or progress for 1000 ms"), "{error:#}");
}
