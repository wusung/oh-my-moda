//! SA-359 批次 2b（REQ-319 FR-319-21、AC-319-18）：初始化後開一條 GET 推送串流接收通知；
//! 405 停止、其餘失敗重連；連線釋放後不再發 GET。使用本機串流 stub，不連外部網路。

use super::sa359_stream_stub::{StreamReq, StreamResp, StreamStub};
use oh_my_moda_config::mcp::McpConfig;
use oh_my_moda_mcp::{McpClient, McpClientPool, McpTimeouts};
use serde_json::{json, Value};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

const CHANGED: &str = "data: {\"jsonrpc\":\"2.0\",\"method\":\"notifications/tools/list_changed\"}\n\n";
const OTHER: &str = "data: {\"jsonrpc\":\"2.0\",\"method\":\"notifications/other\"}\n\n";

fn json_reply(req: &StreamReq, result: Value) -> StreamResp {
    let body = json!({"jsonrpc": "2.0", "id": req.rpc()["id"], "result": result}).to_string();
    StreamResp::Plain { status: 200, content_type: "application/json", body, extra: vec![("Mcp-Session-Id", "sess-1")] }
}

fn status(status: u16) -> StreamResp {
    StreamResp::Plain { status, content_type: "text/plain", body: String::new(), extra: vec![] }
}

/// 一般的 POST 都成功；第 n 個 GET（從 0 起）由 `on_get` 決定。
fn stub(on_get: impl Fn(usize) -> StreamResp + Send + Sync + 'static) -> StreamStub {
    let gets = AtomicUsize::new(0);
    StreamStub::start(move |req| match (req.method.as_str(), req.rpc_method().as_str()) {
        ("GET", _) => on_get(gets.fetch_add(1, Ordering::SeqCst)),
        (_, "initialize") => json_reply(req, json!({"protocolVersion": "2025-11-25", "capabilities": {"tools": {}}})),
        (_, "tools/call") => json_reply(req, json!({"content": [{"type": "text", "text": "hi"}], "isError": false})),
        _ => status(202),
    })
}

fn config(stub: &StreamStub) -> McpConfig {
    McpConfig::from_str(&json!({"mcpServers": {"web": {"type": "http", "url": stub.url("/mcp")}}}).to_string()).unwrap()
}

fn timeouts() -> McpTimeouts {
    McpTimeouts { startup: Duration::from_secs(10), request: Duration::from_secs(10), tool_call: Duration::from_secs(10), idle: None, stdio_idle: None }
}

fn pool(stub: &StreamStub) -> McpClientPool {
    McpClientPool::new(config(stub), timeouts())
}

/// 等待條件成立；15 秒內沒有成立就失敗。
async fn wait_for(what: &str, cond: impl Fn() -> bool) {
    for _ in 0..300 {
        if cond() {
            return;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    panic!("逾時：{what}");
}

async fn call(client: &McpClient) {
    let out = client.call_tool("echo", json!({})).await.expect("工具呼叫");
    assert_eq!(out["content"][0]["text"], "hi", "{out:?}");
}

/// #7（AC-319-18）：405 之後不再嘗試。第一次重連在 1 秒後，所以等 2.5 秒；對照是 #9，同樣時間內會有第二次。
#[tokio::test]
async fn get_405_stops_push_and_call_succeeds() {
    let stub = stub(|_| status(405));
    let pool = pool(&stub);
    let client = pool.client("web").await.expect("connect");
    wait_for("第一個 GET", || stub.count_get() == 1).await;
    call(&client).await;
    tokio::time::sleep(Duration::from_millis(2500)).await;
    assert_eq!(stub.count_get(), 1);
}

/// #8：推送的 `list_changed` 設定旗標；對照：同一條串流先送其他通知時旗標為假。
#[tokio::test]
async fn pushed_list_changed_sets_flag() {
    let stub = stub(|n| {
        let text = if n == 0 { OTHER } else { CHANGED };
        StreamResp::Sse { segments: vec![text.into()], delay: Duration::ZERO }
    });
    let pool = pool(&stub);
    let client = pool.client("web").await.expect("connect");
    wait_for("第一個 GET", || stub.count_get() == 1).await;
    tokio::time::sleep(Duration::from_millis(500)).await;
    assert!(!client.take_tools_changed(), "其他通知不設定旗標");
    wait_for("list_changed 旗標", || client.take_tools_changed()).await;
}

/// #9：一直斷線時間隔遞增，期間工具呼叫成功；重連帶 session。
#[tokio::test]
async fn push_reconnects_with_growing_intervals() {
    let stub = stub(|_| status(503));
    let pool = pool(&stub);
    let client = pool.client("web").await.expect("connect");
    wait_for("第一個 GET", || stub.count_get() >= 1).await;
    call(&client).await;
    wait_for("第三個 GET", || stub.count_get() >= 3).await;
    let at = stub.get_instants();
    let (first, second) = (at[1] - at[0], at[2] - at[1]);
    assert!(first >= Duration::from_secs(1) && second >= Duration::from_secs(2), "{first:?} {second:?}");
    assert!(stub.gets().iter().all(|r| r.header("Mcp-Session-Id") == Some("sess-1") && r.header("Last-Event-ID").is_none()));
}

/// 收到內容後間隔回到 1 秒；重連帶最近一次的事件 id。
#[tokio::test]
async fn content_resets_the_interval_and_id_is_sent() {
    let stub = stub(|n| match n {
        0 | 1 => status(503),
        _ => StreamResp::Sse { segments: vec![format!("id: e{n}\n\n")], delay: Duration::ZERO },
    });
    let pool = pool(&stub);
    let _client = pool.client("web").await.expect("connect");
    wait_for("第四個 GET", || stub.count_get() >= 4).await;
    let at = stub.get_instants();
    // 沒有重設的話，第三次等待是 4 秒。
    assert!(at[3] - at[2] < Duration::from_secs(3), "{:?}", at[3] - at[2]);
    assert_eq!(stub.gets()[3].header("Last-Event-ID"), Some("e2"));
}

/// #12：等待標頭、讀取串流時釋放連線，stub 都要看到連線關閉。
#[tokio::test]
async fn dropping_the_pool_closes_the_push_connection() {
    for open in [false, true] {
        let stub = stub(move |_| if open { StreamResp::SseHold { segment: OTHER.into() } } else { StreamResp::Hold });
        let pool = pool(&stub);
        let client = pool.client("web").await.expect("connect");
        wait_for("第一個 GET", || stub.count_get() == 1).await;
        tokio::time::sleep(Duration::from_millis(300)).await;
        assert_eq!(stub.closed(), 0, "對照：釋放之前連線開著（open={open}）");
        drop((pool, client));
        wait_for("推送連線關閉", || stub.closed() == 1).await;
        tokio::time::sleep(Duration::from_millis(1500)).await;
        assert_eq!(stub.count_get(), 1, "open={open}");
    }
}

/// #12：重連等待期間釋放連線，之後沒有新的 GET（對照是 #9：沒有釋放時 1 秒後就有）。
#[tokio::test]
async fn dropping_the_pool_while_waiting_stops_reconnecting() {
    let stub = stub(|_| status(503));
    let pool = pool(&stub);
    let client = pool.client("web").await.expect("connect");
    wait_for("第一個 GET", || stub.count_get() == 1).await;
    tokio::time::sleep(Duration::from_millis(300)).await;
    drop((pool, client));
    tokio::time::sleep(Duration::from_millis(2500)).await;
    assert_eq!(stub.count_get(), 1);
}

/// #12：`shutdown()` 也中止推送串流，即使還有人持有 client。
#[tokio::test]
async fn shutdown_closes_the_push_connection() {
    let stub = stub(|_| StreamResp::Hold);
    let pool = pool(&stub);
    let _client = pool.client("web").await.expect("connect");
    wait_for("第一個 GET", || stub.count_get() == 1).await;
    pool.shutdown().await;
    wait_for("推送連線關閉", || stub.closed() == 1).await;
    tokio::time::sleep(Duration::from_millis(1500)).await;
    assert_eq!(stub.count_get(), 1);
}

/// #13：`McpClient::connect`（健康檢查）不開 GET；對照：同一個 stub 用 pool 連線會開。
#[tokio::test]
async fn connect_does_not_open_push_get() {
    let stub = stub(|_| StreamResp::Hold);
    let config = config(&stub);
    let client = McpClient::connect("web", config.server("web").unwrap(), timeouts(), None).await.expect("connect");
    tokio::time::sleep(Duration::from_millis(1000)).await;
    assert_eq!(stub.count_get(), 0);
    drop(client);
    let pool = pool(&stub);
    let _client = pool.client("web").await.expect("connect via pool");
    wait_for("第一個 GET", || stub.count_get() == 1).await;
}
