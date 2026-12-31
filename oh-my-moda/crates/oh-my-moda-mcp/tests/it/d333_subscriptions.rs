//! D-333（REQ-261，HTTP 部分）：新版伺服器的工具清單變動訂閱（`subscriptions/listen`）。
//!
//! 訂閱由連線池啟動的背景工作送出，所以一律經過 `McpClientPool`。第一次重新訂閱在 1 秒後，
//! 「沒有再訂閱」的斷言都等到超過這個時間，並有會再訂閱的對照。不連外部網路。

use super::sa359_stream_stub::{StreamReq, StreamResp, StreamStub};
use oh_my_moda_config::mcp::McpConfig;
use oh_my_moda_mcp::{McpClient, McpClientPool, McpTimeouts};
use serde_json::{json, Value};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::Duration;

const LISTEN: &str = "subscriptions/listen";
const CHANGED: &str = "data: {\"jsonrpc\":\"2.0\",\"method\":\"notifications/tools/list_changed\",\"params\":{}}\n\n";
/// 超過第一次重新訂閱的間隔（1 秒）。
const PAST_FIRST_RETRY: Duration = Duration::from_millis(2500);

fn body(status: u16, body: Value) -> StreamResp {
    StreamResp::Plain { status, content_type: "application/json", body: body.to_string(), extra: vec![] }
}

fn result(req: &StreamReq, result: Value) -> StreamResp {
    body(200, json!({"jsonrpc": "2.0", "id": req.rpc()["id"], "result": result}))
}

fn event(message: Value) -> String {
    format!("data: {message}\n\n")
}

/// 訂閱的確認，`notifications` 是伺服器答應的項目。
fn ack(req: &StreamReq, notifications: Value) -> String {
    let meta = json!({"io.modelcontextprotocol/subscriptionId": req.rpc()["id"]});
    event(json!({
        "jsonrpc": "2.0",
        "method": "notifications/subscriptions/acknowledged",
        "params": {"_meta": meta, "notifications": notifications},
    }))
}

fn accepted(req: &StreamReq) -> String {
    ack(req, json!({"toolsListChanged": true}))
}

/// 送完就關閉的 SSE。
fn sse(text: String) -> StreamResp {
    StreamResp::Sse { segments: vec![text], delay: Duration::ZERO }
}

/// 訂閱以外的請求。`modern` 決定協定版本，`tools` 是宣告的 `capabilities.tools`。
fn server(req: &StreamReq, modern: bool, tools: Value) -> StreamResp {
    let error = json!({"jsonrpc": "2.0", "id": req.rpc()["id"], "error": {"code": -32601, "message": "stub says no"}});
    match req.rpc_method().as_str() {
        "server/discover" if modern => result(req, json!({"supportedVersions": ["2026-07-28"], "capabilities": {"tools": tools}})),
        "initialize" if !modern => result(req, json!({"protocolVersion": "2025-11-25", "capabilities": {"tools": tools}})),
        "tools/call" => result(req, json!({"content": [{"type": "text", "text": "hi"}], "isError": false})),
        method if method.starts_with("notifications/") => {
            StreamResp::Plain { status: 202, content_type: "text/plain", body: String::new(), extra: vec![] }
        }
        _ => body(404, error),
    }
}

/// 會通知清單變動的新版伺服器；第 n 次訂閱（從 0 起）由 `listen` 回應。
fn listening(listen: impl Fn(&StreamReq, usize) -> StreamResp + Send + Sync + 'static) -> StreamStub {
    let count = AtomicUsize::new(0);
    StreamStub::start(move |req| match req.rpc_method().as_str() {
        LISTEN => listen(req, count.fetch_add(1, Ordering::SeqCst)),
        _ => server(req, true, json!({"listChanged": true})),
    })
}

fn pool(stub: &StreamStub, request: Duration) -> McpClientPool {
    let config = json!({"mcpServers": {"web": {"type": "http", "url": stub.url("/mcp")}}}).to_string();
    let timeouts = McpTimeouts { startup: Duration::from_secs(10), request, tool_call: request, idle: Some(Duration::from_millis(500)), stdio_idle: None };
    McpClientPool::new(McpConfig::from_str(&config).unwrap(), timeouts)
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

fn listens(stub: &StreamStub) -> Vec<StreamReq> {
    stub.seen().into_iter().filter(|req| req.rpc_method() == LISTEN).collect()
}

/// 訂閱請求的格式與其他新版請求相同；確認本身不算變動，之後的通知才算。
#[tokio::test]
async fn subscribes_and_sees_changes() {
    let stub = listening(|req, _| StreamResp::Sse { segments: vec![accepted(req), CHANGED.into()], delay: Duration::from_secs(3) });
    let pool = pool(&stub, Duration::from_secs(10));
    let client = pool.client("web").await.unwrap();
    wait_for("訂閱", || stub.count_rpc(LISTEN) == 1).await;
    tokio::time::sleep(Duration::from_millis(500)).await;
    assert!(!client.take_tools_changed(), "第一次確認不需要重新列出工具");
    wait_for("清單變動", || client.take_tools_changed()).await;

    let request = &listens(&stub)[0];
    let params = &request.rpc()["params"];
    assert_eq!(params["notifications"], json!({"toolsListChanged": true}));
    for key in ["protocolVersion", "clientCapabilities", "clientInfo"] {
        assert!(!params["_meta"][format!("io.modelcontextprotocol/{key}")].is_null(), "缺少 {key}：{params}");
    }
    assert_eq!(request.header("Mcp-Method"), Some(LISTEN));
    assert_eq!(request.header("MCP-Protocol-Version"), Some("2026-07-28"));
    assert_eq!(request.header("Last-Event-ID"), None);
    assert_eq!(stub.count_get(), 0, "新版沒有 GET 串流");
}

/// 沒有宣告就不訂閱，也不開 GET；舊版宣告了仍使用 GET。對照：只差宣告的新版伺服器會訂閱。
#[tokio::test]
async fn only_modern_servers_that_declare_it_are_subscribed() {
    let start = |modern: bool, tools: Value| StreamStub::start(move |req| server(req, modern, tools.clone()));
    let (missing, off) = (start(true, json!({})), start(true, json!({"listChanged": false})));
    let (legacy, declared) = (start(false, json!({"listChanged": true})), start(true, json!({"listChanged": true})));
    let mut pools = Vec::new();
    for stub in [&missing, &off, &legacy, &declared] {
        let pool = pool(stub, Duration::from_secs(10));
        call_ok(&*pool.client("web").await.unwrap()).await;
        pools.push(pool);
    }
    wait_for("對照：訂閱", || declared.count_rpc(LISTEN) == 1).await;
    wait_for("對照：舊版的 GET", || legacy.gets().len() == 1).await;
    tokio::time::sleep(Duration::from_secs(1)).await;
    for stub in [&missing, &off] {
        assert_eq!((stub.count_rpc(LISTEN), stub.count_get()), (0, 0));
    }
    assert_eq!(legacy.count_rpc(LISTEN), 0);
}

/// 伺服器拒絕、回錯誤、不是 SSE，或沒有答應：不再訂閱，工具照常可用。
/// 對照：伺服器以 `result` 正常結束、503、沒有確認就斷線時會再訂閱。
#[tokio::test]
async fn refused_subscriptions_stop_and_tools_keep_working() {
    let reply = |key: &str, value: Value, req: &StreamReq| {
        let mut message = json!({"jsonrpc": "2.0", "id": req.rpc()["id"]});
        message[key] = value;
        message
    };
    let error = json!({"code": -32603, "message": "no"});
    let (in_stream, in_json) = (error.clone(), error);
    let stopped = [
        ("404", listening(|_, _| body(404, json!({})))),
        ("SSE 中的錯誤", listening(move |req, _| sse(accepted(req) + &event(reply("error", in_stream.clone(), req))))),
        ("JSON 錯誤", listening(move |req, _| body(200, reply("error", in_json.clone(), req)))),
        ("沒有答應", listening(|req, _| StreamResp::SseHold { segment: ack(req, json!({})) })),
    ];
    let retried = [
        ("正常結束", listening(move |req, _| sse(accepted(req) + &event(reply("result", json!({"resultType": "complete"}), req))))),
        ("503", listening(|_, _| body(503, json!({})))),
        ("斷線", listening(|_, _| StreamResp::Close)),
    ];
    let mut clients = Vec::new();
    for (name, stub) in stopped.iter().chain(&retried) {
        let pool = pool(stub, Duration::from_secs(10));
        let client = pool.client("web").await.unwrap();
        wait_for(name, || stub.count_rpc(LISTEN) >= 1).await;
        clients.push((pool, client));
    }
    tokio::time::sleep(PAST_FIRST_RETRY).await;
    for (name, stub) in &retried {
        wait_for(name, || stub.count_rpc(LISTEN) >= 2).await;
    }
    for (name, stub) in &stopped {
        assert_eq!(stub.count_rpc(LISTEN), 1, "{name}");
    }
    for (_, client) in &clients {
        call_ok(client).await;
    }
}

/// 重新訂閱成功後要重新列出工具；每次用新的 id。伺服器一確認就關閉時，間隔照樣拉長（1 秒、2 秒）。
#[tokio::test]
async fn resubscribing_asks_for_a_new_list() {
    let stub = listening(|req, _| sse(accepted(req)));
    let pool = pool(&stub, Duration::from_secs(10));
    let client = pool.client("web").await.unwrap();
    wait_for("第一次訂閱", || stub.count_rpc(LISTEN) == 1).await;
    tokio::time::sleep(Duration::from_millis(300)).await;
    assert!(!client.take_tools_changed(), "第一次確認不需要重新列出工具");
    wait_for("重新訂閱後的旗標", || client.take_tools_changed()).await;
    wait_for("第三次訂閱", || stub.count_rpc(LISTEN) == 3).await;

    let listens = listens(&stub);
    let ids: std::collections::HashSet<String> = listens.iter().map(|req| req.rpc()["id"].to_string()).collect();
    assert_eq!(ids.len(), 3, "{ids:?}");
    let gap = listens[2].instant - listens[1].instant;
    assert!(gap >= Duration::from_millis(1900), "{gap:?}");
}

/// 沒有通知時串流一直開著，不受單次請求與閒置上限限制，也不影響工具呼叫；關閉或釋放連線時結束。
#[tokio::test]
async fn open_subscription_ends_with_the_connection() {
    for shutdown in [true, false] {
        let stub = listening(|req, _| StreamResp::SseHold { segment: accepted(req) });
        let pool = pool(&stub, Duration::from_millis(500));
        let client = pool.client("web").await.unwrap();
        wait_for("訂閱", || stub.count_rpc(LISTEN) == 1).await;
        tokio::time::sleep(Duration::from_millis(1500)).await;
        call_ok(&client).await;
        assert_eq!((stub.closed(), stub.count_rpc(LISTEN)), (0, 1), "訂閱要持續開著");
        if shutdown {
            pool.shutdown().await;
        } else {
            drop((client, pool));
        }
        wait_for("連線關閉", || stub.closed() == 1).await;
        tokio::time::sleep(PAST_FIRST_RETRY).await;
        assert_eq!(stub.count_rpc(LISTEN), 1, "shutdown={shutdown}：關閉後不再訂閱");
    }
}

/// 沒有宣告的伺服器重新啟動後開始宣告：恢復連線後就訂閱。
#[tokio::test]
async fn restarted_server_is_subscribed_once_it_declares_support() {
    let declares = Arc::new(AtomicBool::new(false));
    let flag = declares.clone();
    let stub = StreamStub::start(move |req| match req.rpc_method().as_str() {
        LISTEN => StreamResp::SseHold { segment: accepted(req) },
        _ => server(req, true, json!({"listChanged": flag.load(Ordering::SeqCst)})),
    });
    let pool = pool(&stub, Duration::from_secs(10));
    let client = pool.client("web").await.unwrap();
    call_ok(&client).await;
    tokio::time::sleep(Duration::from_millis(500)).await;
    assert_eq!(stub.count_rpc(LISTEN), 0);

    stub.stop();
    client.call_tool("echo", json!({})).await.expect_err("伺服器已停止");
    declares.store(true, Ordering::SeqCst);
    stub.restart();
    wait_for("恢復後訂閱", || stub.count_rpc(LISTEN) == 1).await;
    call_ok(&client).await;
}
