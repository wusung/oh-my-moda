//! SA-359 批次 2b commit 2（REQ-319 FR-319-21、AC-319-18）：初始化後開一條 GET 推送串流，
//! 接收 list_changed 等通知；405 停止、其餘失敗重連；連線釋放後不再發 GET。
//! 使用 `sa359_stream_stub` 的本機串流 stub；不連外部網路。

use super::sa359_stream_stub::{StreamReq, StreamResp, StreamStub};
use oh_my_moda_config::mcp::McpConfig;
use oh_my_moda_mcp::{McpClient, McpClientPool, McpTimeouts};
use serde_json::json;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

fn notif_resp() -> StreamResp {
    StreamResp::Plain { status: 202, content_type: "text/plain", body: String::new(), extra: vec![] }
}

/// 工具呼叫結果的 SSE（一個事件）。
fn result_sse(call_id: u64) -> String {
    format!(
        "data: {{\"jsonrpc\":\"2.0\",\"id\":{},\"result\":{{\"content\":[{{\"type\":\"text\",\"text\":\"hi\"}}],\"isError\":false}}}}\n\n",
        call_id
    )
}

/// 透過 pool 連線（連線成功後啟動推送串流）。
async fn connect_pooled(stub: &StreamStub) -> anyhow::Result<Arc<McpClient>> {
    let config = McpConfig::from_str(
        &json!({"mcpServers": {"web": {"type": "http", "url": stub.url("/mcp")}}}).to_string(),
    )
    .unwrap();
    let timeouts = McpTimeouts { startup: Duration::from_secs(10), request: Duration::from_secs(10), idle: None };
    McpClientPool::new(config, timeouts).client("web").await
}

/// 等待條件成立，最多 8 秒。
async fn wait_for<F>(mut cond: F) where F: FnMut() -> bool {
    for _ in 0..160 {
        if cond() {
            return;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
}

/// #7：GET 回 405：工具呼叫成功；GET 只有 1 次。
#[tokio::test]
async fn get_405_stops_push_and_call_succeeds() {
    let call_count = Arc::new(AtomicUsize::new(0));
    let cc = call_count.clone();
    let stub = StreamStub::start(move |req: &StreamReq| {
        match req.method.as_str() {
            "POST" => match req.rpc_method().as_str() {
                "initialize" => {
                    StreamResp::Plain { status: 200, content_type: "application/json", body: json!({"jsonrpc":"2.0","id":1,"result":{"protocolVersion":"2025-11-25","capabilities":{"tools":{}}}}).to_string(), extra: vec![("Mcp-Session-Id", "sess-1")] }
                }
                "notifications/initialized" => notif_resp(),
                "tools/call" => {
                    cc.fetch_add(1, Ordering::SeqCst);
                    let id = req.rpc()["id"].as_u64().unwrap_or(0);
                    StreamResp::Plain { status: 200, content_type: "application/json", body: json!({"jsonrpc":"2.0","id":id,"result":{"content":[{"type":"text","text":"hi"}],"isError":false}}).to_string(), extra: vec![] }
                }
                _ => notif_resp(),
            },
            "GET" => StreamResp::Plain { status: 405, content_type: "text/plain", body: String::new(), extra: vec![] },
            _ => StreamResp::Close,
        }
    });
    let client = connect_pooled(&stub).await.expect("connect");
    wait_for(|| stub.count_get() >= 1).await;
    let out = client.call_tool("echo", json!({})).await.expect("call ok");
    assert_eq!(out["content"][0]["text"], "hi", "{out:?}");
    assert_eq!(call_count.load(Ordering::SeqCst), 1, "tools/call 恰好 1 次");
    assert_eq!(stub.count_get(), 1, "405 停止推送，GET 只有 1 次");
}

/// #8：推送 `list_changed` 設定 `take_tools_changed()` 旗標；對照：沒有推送時為假。
#[tokio::test]
async fn pushed_list_changed_sets_flag() {
    let stub = StreamStub::start(|req: &StreamReq| {
        match req.method.as_str() {
            "POST" => match req.rpc_method().as_str() {
                "initialize" => {
                    StreamResp::Plain { status: 200, content_type: "application/json", body: json!({"jsonrpc":"2.0","id":1,"result":{"protocolVersion":"2025-11-25","capabilities":{"tools":{}}}}).to_string(), extra: vec![("Mcp-Session-Id", "sess-1")] }
                }
                "notifications/initialized" => notif_resp(),
                _ => notif_resp(),
            },
            "GET" => StreamResp::Sse { segments: vec!["data: {\"jsonrpc\":\"2.0\",\"method\":\"notifications/tools/list_changed\"}\n\n".into()], delay: Duration::ZERO },
            _ => StreamResp::Close,
        }
    });
    let client = connect_pooled(&stub).await.expect("connect");
    let mut seen = false;
    for _ in 0..200 {
        if client.take_tools_changed() { seen = true; break; }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    assert!(seen, "推送的 list_changed 應設定旗標");
    assert!(stub.count_get() >= 1);
}

/// #8 對照：沒有推送時旗標為假。
#[tokio::test]
async fn no_list_changed_keeps_flag_false() {
    let stub = StreamStub::start(|req: &StreamReq| {
        match req.method.as_str() {
            "POST" => match req.rpc_method().as_str() {
                "initialize" => {
                    StreamResp::Plain { status: 200, content_type: "application/json", body: json!({"jsonrpc":"2.0","id":1,"result":{"protocolVersion":"2025-11-25","capabilities":{"tools":{}}}}).to_string(), extra: vec![("Mcp-Session-Id", "sess-1")] }
                }
                "notifications/initialized" => notif_resp(),
                _ => notif_resp(),
            },
            "GET" => StreamResp::Sse { segments: vec!["data: {}\n\n".into()], delay: Duration::ZERO },
            _ => StreamResp::Close,
        }
    });
    let client = connect_pooled(&stub).await.expect("connect");
    tokio::time::sleep(Duration::from_millis(700)).await; // 讓推送跑一輪
    assert!(!client.take_tools_changed(), "沒有推送時旗標應為假");
}

/// #9：推送串流一直斷線，間隔遞增；期間工具呼叫成功。
#[tokio::test]
async fn push_reconnects_with_growing_intervals() {
    let call_count = Arc::new(AtomicUsize::new(0));
    let cc = call_count.clone();
    let stub = StreamStub::start(move |req: &StreamReq| {
        match req.method.as_str() {
            "POST" => match req.rpc_method().as_str() {
                "initialize" => {
                    StreamResp::Plain { status: 200, content_type: "application/json", body: json!({"jsonrpc":"2.0","id":1,"result":{"protocolVersion":"2025-11-25","capabilities":{"tools":{}}}}).to_string(), extra: vec![("Mcp-Session-Id", "sess-1")] }
                }
                "notifications/initialized" => notif_resp(),
                "tools/call" => {
                    cc.fetch_add(1, Ordering::SeqCst);
                    let id = req.rpc()["id"].as_u64().unwrap_or(0);
                    StreamResp::Plain { status: 200, content_type: "application/json", body: json!({"jsonrpc":"2.0","id":id,"result":{"content":[{"type":"text","text":"hi"}],"isError":false}}).to_string(), extra: vec![] }
                }
                _ => notif_resp(),
            },
            "GET" => StreamResp::Close, // 立即斷線，迫使重連
            _ => StreamResp::Close,
        }
    });
    let client = connect_pooled(&stub).await.expect("connect");
    wait_for(|| stub.get_instants().len() >= 3).await;
    let insts = stub.get_instants();
    let g0 = insts[1].duration_since(insts[0]);
    let g1 = insts[2].duration_since(insts[1]);
    assert!(g0 >= Duration::from_secs(1) && g0 < Duration::from_secs(2), "第一個間隔應約 1 秒：{g0:?}");
    assert!(g1 >= Duration::from_secs(2) && g1 < Duration::from_secs(3), "第二個間隔應約 2 秒：{g1:?}");
    // 推送不斷線期間，工具呼叫仍可成功。
    let out = client.call_tool("echo", json!({})).await.expect("call ok");
    assert_eq!(out["content"][0]["text"], "hi", "{out:?}");
    assert_eq!(call_count.load(Ordering::SeqCst), 1, "tools/call 恰好 1 次");
}

/// #12：丟棄 pool 後，stub 看到推送連線關閉，之後沒有新的 GET。
#[tokio::test]
async fn dropping_pool_stops_push_get() {
    let stub = StreamStub::start(|req: &StreamReq| {
        match req.method.as_str() {
            "POST" => match req.rpc_method().as_str() {
                "initialize" => {
                    StreamResp::Plain { status: 200, content_type: "application/json", body: json!({"jsonrpc":"2.0","id":1,"result":{"protocolVersion":"2025-11-25","capabilities":{"tools":{}}}}).to_string(), extra: vec![("Mcp-Session-Id", "sess-1")] }
                }
                "notifications/initialized" => notif_resp(),
                _ => notif_resp(),
            },
            "GET" => StreamResp::Hold, // 保持連線直到用戶端關閉
            _ => StreamResp::Close,
        }
    });
    let config = McpConfig::from_str(
        &json!({"mcpServers": {"web": {"type": "http", "url": stub.url("/mcp")}}}).to_string(),
    )
    .unwrap();
    let server = config.server("web").unwrap();
    let timeouts = McpTimeouts { startup: Duration::from_secs(10), request: Duration::from_secs(10), idle: None };
    let pool = McpClientPool::new(config, timeouts);
    let client = pool.client("web").await.expect("connect");
    wait_for(|| stub.count_get() >= 1).await;
    let before = stub.count_get();
    drop(pool);
    // `client` 也一併失效，連線與推送任務皆釋放。
    drop(client);
    tokio::time::sleep(Duration::from_millis(800)).await;
    assert_eq!(stub.count_get(), before, "釋放 pool 後不得有新的 GET");
}

/// #13：`McpClient::connect`（健康檢查）不開 GET。
#[tokio::test]
async fn connect_does_not_open_push_get() {
    let stub = StreamStub::start(|_req: &StreamReq| StreamResp::Close);
    let config = McpConfig::from_str(
        &json!({"mcpServers": {"web": {"type": "http", "url": stub.url("/mcp")}}}).to_string(),
    )
    .unwrap();
    let server = config.server("web").unwrap();
    let timeouts = McpTimeouts { startup: Duration::from_secs(10), request: Duration::from_secs(10), idle: None };
    McpClient::connect("web", server, timeouts, None).await.expect("connect");
    tokio::time::sleep(Duration::from_millis(500)).await;
    assert_eq!(stub.count_get(), 0, "connect 不得開啟推送 GET");
    // 對照：pool.client 會開 GET。
    let pool = McpClientPool::new(config, timeouts);
    let client = pool.client("web").await.expect("connect via pool");
    wait_for(|| stub.count_get() >= 1).await;
    drop(client);
    drop(pool);
}
