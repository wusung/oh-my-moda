//! SA-359 批次 2b（REQ-319 FR-319-23、AC-319-20）：HTTP 伺服器在會話中停掉後，在背景重連；
//! 5 次都失敗就停止，由下一次呼叫再試一次。使用可停掉再啟動的本機 stub，不連外部網路。

use super::sa359_stream_stub::{StreamReq, StreamResp, StreamStub};
use oh_my_moda_config::mcp::McpConfig;
use oh_my_moda_mcp::{McpClient, McpClientPool, McpServerError, McpTimeouts};
use serde_json::{json, Value};
use std::sync::atomic::{AtomicU16, Ordering};
use std::sync::Arc;
use std::time::Duration;

/// 測試用的重連等待：第一次留時間重新啟動 stub，其餘縮短。
const DELAYS: [Duration; 5] = [
    Duration::from_millis(600),
    Duration::from_millis(100),
    Duration::from_millis(100),
    Duration::from_millis(100),
    Duration::from_millis(100),
];
/// 遠大於 [`DELAYS`] 的總和（1 秒）：這段時間後沒有動作，就是已經停止。
const SETTLED: Duration = Duration::from_millis(2000);

fn reply(req: &StreamReq, result: Value) -> StreamResp {
    let body = json!({"jsonrpc": "2.0", "id": req.rpc()["id"], "result": result}).to_string();
    StreamResp::Plain { status: 200, content_type: "application/json", body, extra: vec![("Mcp-Session-Id", "sess-1")] }
}

fn status(status: u16) -> StreamResp {
    StreamResp::Plain { status, content_type: "text/plain", body: String::new(), extra: vec![] }
}

/// `init` 是 `initialize` 的回應狀態，可在測試中改變；推送串流保持開啟。
fn stub(init: &Arc<AtomicU16>) -> StreamStub {
    let init = init.clone();
    StreamStub::start(move |req| match (req.method.as_str(), req.rpc_method().as_str()) {
        ("GET", _) => StreamResp::SseHold { segment: ": open\n\n".into() },
        (_, "initialize") => match init.load(Ordering::SeqCst) {
            200 => reply(req, json!({"protocolVersion": "2025-11-25", "capabilities": {"tools": {}}})),
            code => status(code),
        },
        (_, "tools/call") => reply(req, json!({"content": [{"type": "text", "text": "hi"}], "isError": false})),
        _ => status(202),
    })
}

fn pool(stub: &StreamStub) -> McpClientPool {
    let config = json!({"mcpServers": {"web": {"type": "http", "url": stub.url("/mcp")}}}).to_string();
    let timeouts = McpTimeouts { startup: Duration::from_secs(10), request: Duration::from_secs(10), tool_call: Duration::from_secs(10), idle: None, stdio_idle: None };
    McpClientPool::new(McpConfig::from_str(&config).unwrap(), timeouts).with_reconnect_delays(DELAYS)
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

async fn call_ok(client: &McpClient) {
    let out = client.call_tool("echo", json!({})).await.expect("工具呼叫");
    assert_eq!(out["content"][0]["text"], "hi", "{out:?}");
}

async fn call_err(client: &McpClient) -> anyhow::Error {
    client.call_tool("echo", json!({})).await.expect_err("呼叫應失敗")
}

/// 連線、停掉伺服器並以一次失敗的呼叫觸發重連，再以 `init` 狀態重新啟動。
async fn restart_with(init: &Arc<AtomicU16>, stub: &StreamStub, pool: &McpClientPool, code: u16) -> Arc<McpClient> {
    let client = pool.client("web").await.expect("connect");
    wait_for("推送串流", || stub.count_get() == 1).await;
    call_ok(&client).await;
    assert!(!client.take_tools_changed(), "對照：斷線前沒有標記");
    stub.stop();
    init.store(code, Ordering::SeqCst);
    let err = call_err(&client).await.to_string();
    // 重連期間回報原本的錯誤，不說明重連結果。
    assert!(err.contains("request 'tools/call' failed") && !err.contains("is disconnected"), "{err}");
    stub.restart();
    client
}

/// #10（AC-319-20）：重新啟動後自動恢復，只多一次 `initialize`；推送串流也恢復，並重新探索工具。
#[tokio::test]
async fn restarted_server_is_reconnected_in_the_background() {
    let init = Arc::new(AtomicU16::new(200));
    let stub = stub(&init);
    let pool = pool(&stub);
    let client = restart_with(&init, &stub, &pool, 200).await;
    wait_for("第二次 initialize", || stub.count_rpc("initialize") == 2).await;
    wait_for("工具清單標記", || client.take_tools_changed()).await;
    wait_for("推送串流恢復", || stub.count_get() == 2).await;
    call_ok(&client).await;
    tokio::time::sleep(SETTLED).await;
    assert_eq!(stub.count_rpc("initialize"), 2, "恢復後不再重連");
    assert_eq!(stub.count_rpc("tools/call"), 2, "失敗的呼叫沒有重送");
}

/// #11：5 次都失敗後停止；之後每次呼叫只試一次，伺服器恢復後的下一次呼叫成功。
#[tokio::test]
async fn gives_up_after_five_attempts_until_the_next_call() {
    let init = Arc::new(AtomicU16::new(200));
    let stub = stub(&init);
    let pool = pool(&stub);
    let client = restart_with(&init, &stub, &pool, 503).await;
    // 首次連線 1 次＋重連 5 次。
    wait_for("五次重連", || stub.count_rpc("initialize") == 6).await;
    tokio::time::sleep(SETTLED).await;
    assert_eq!(stub.count_rpc("initialize"), 6);
    assert_eq!(stub.count_get(), 1, "斷線期間推送串流暫停");

    let err = call_err(&client).await.to_string();
    assert!(err.contains("is disconnected") && err.contains("the next call will try again"), "{err}");
    tokio::time::sleep(SETTLED).await;
    assert_eq!(stub.count_rpc("initialize"), 7, "只試一次，不再啟動背景重連");
    assert_eq!(stub.count_rpc("tools/call"), 1, "沒有恢復就不送出呼叫");

    init.store(200, Ordering::SeqCst);
    call_ok(&client).await;
    assert_eq!(stub.count_rpc("initialize"), 8);
    wait_for("推送串流恢復", || stub.count_get() == 2).await;
}

/// 401 立刻停止，不用完 5 次；下一次呼叫的錯誤保留型別。
#[tokio::test]
async fn unauthorized_stops_reconnecting() {
    let init = Arc::new(AtomicU16::new(200));
    let stub = stub(&init);
    let pool = pool(&stub);
    let client = restart_with(&init, &stub, &pool, 401).await;
    wait_for("第一次重連", || stub.count_rpc("initialize") == 2).await;
    tokio::time::sleep(SETTLED).await;
    assert_eq!(stub.count_rpc("initialize"), 2);
    let err = call_err(&client).await;
    assert!(matches!(err.downcast_ref::<McpServerError>(), Some(McpServerError::Unauthorized { .. })), "{err:?}");
}

/// 沒有任何呼叫時，推送串流的 GET 被拒也會觸發重連。
#[tokio::test]
async fn push_stream_failure_also_reconnects() {
    let init = Arc::new(AtomicU16::new(200));
    let stub = stub(&init);
    let pool = pool(&stub);
    let _client = pool.client("web").await.expect("connect");
    wait_for("推送串流", || stub.count_get() == 1).await;
    stub.stop();
    // 推送串流 1 秒後重試並被拒，再過 600 毫秒才是第一次重連。
    tokio::time::sleep(Duration::from_millis(1500)).await;
    stub.restart();
    wait_for("第二次 initialize", || stub.count_rpc("initialize") == 2).await;
    wait_for("推送串流恢復", || stub.count_get() == 2).await;
}

/// 等待重連期間釋放 pool 或 `shutdown()`，之後都沒有新的請求（對照是 #10：沒有釋放時會有第二次 `initialize`）。
#[tokio::test]
async fn releasing_the_pool_stops_reconnecting() {
    for shutdown in [false, true] {
        let init = Arc::new(AtomicU16::new(200));
        let stub = stub(&init);
        let pool = pool(&stub);
        let client = restart_with(&init, &stub, &pool, 200).await;
        let before = stub.seen().len();
        if shutdown {
            pool.shutdown().await;
        } else {
            drop((pool, client));
        }
        tokio::time::sleep(SETTLED).await;
        assert_eq!(stub.seen().len(), before, "shutdown={shutdown}");
    }
}
