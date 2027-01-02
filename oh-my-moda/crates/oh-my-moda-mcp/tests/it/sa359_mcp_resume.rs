//! SA-359 批次 2b commit 1（REQ-319 FR-319-22、AC-319-18／19）：HTTP 回應串流中斷時，
//! 以 GET 加 `Last-Event-ID` 接回，不重送 `tools/call`。
//! 使用 `sa359_stream_stub` 的本機串流 stub；不連外部網路。

use super::sa359_stream_stub::{StreamReq, StreamResp, StreamStub};
use oh_my_moda_config::mcp::McpConfig;
use oh_my_moda_mcp::{McpClient, McpTimeouts};
use serde_json::json;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

async fn connect_to(url: &str, request_ms: u64, idle_ms: Option<u64>) -> anyhow::Result<McpClient> {
    let config = McpConfig::from_str(
        &json!({"mcpServers": {"web": {"type": "http", "url": url}}}).to_string(),
    )
    .unwrap();
    let server = config.server("web").unwrap();
    let timeouts = McpTimeouts {
        startup: Duration::from_secs(10),
        request: Duration::from_millis(request_ms),
        tool_call: Duration::from_millis(request_ms),
        idle: idle_ms.map(Duration::from_millis),
        stdio_idle: None,
    };
    McpClient::connect("web", server, timeouts, None).await
}

/// `initialize` 回應（帶 session）。
fn init_resp(req: &StreamReq) -> StreamResp {
    let id = req.rpc()["id"].clone();
    StreamResp::Plain {
        status: 200,
        content_type: "application/json",
        body: json!({"jsonrpc":"2.0","id":id,"result":{"protocolVersion":"2025-11-25","capabilities":{"tools":{}},"serverInfo":{"name":"stub","version":"1"}}}).to_string(),
        extra: vec![("Mcp-Session-Id", "sess-1")],
    }
}

/// 通知回 202。
fn notif_resp() -> StreamResp {
    StreamResp::Plain { status: 202, content_type: "text/plain", body: String::new(), extra: vec![] }
}

/// 工具呼叫結果的 SSE（一個事件）。
fn result_sse(call_id: u64) -> String {
    format!(
        "data: {{\"jsonrpc\":\"2.0\",\"id\":{},\"result\":{{\"content\":[{{\"type\":\"text\",\"text\":\"resumed\"}}],\"isError\":false}}}}\n\n",
        call_id
    )
}

/// 尋找最後一次 tools/call POST 的即時 id 與時間。
fn last_call(reqs: &[StreamReq]) -> Option<(u64, Instant)> {
    reqs.iter()
        .filter(|r| r.method == "POST" && r.rpc_method() == "tools/call")
        .next_back()
        .map(|r| (r.rpc()["id"].as_u64().unwrap_or(0), r.instant))
}

/// #1 AC-319-19：送 `id: e1`、`retry: 300` 後斷線，GET 帶 `Last-Event-ID: e1` 與 session，
/// 結果正確、`tools/call` 恰好 1 次、間隔至少 300 毫秒。
#[tokio::test]
async fn resume_sends_last_event_id_and_session_once() {
    let call_count = Arc::new(AtomicUsize::new(0));
    let cc = call_count.clone();
    let call_id = Arc::new(Mutex::new(None::<u64>));
    let ci = call_id.clone();
    let stub = StreamStub::start(move |req: &StreamReq| {
        match req.method.as_str() {
            "POST" => match req.rpc_method().as_str() {
                "initialize" => init_resp(req),
                "notifications/initialized" => notif_resp(),
                "tools/call" => {
                    cc.fetch_add(1, Ordering::SeqCst);
                    *ci.lock().unwrap() = req.rpc()["id"].as_u64();
                    // 串流中斷：只送 id: e1 與 retry: 300，不送結果，隨即關閉。
                    StreamResp::Sse { segments: vec!["id: e1\nretry: 300\n\n".into()], delay: Duration::ZERO }
                }
                _ => StreamResp::Plain { status: 200, content_type: "application/json", body: json!({}).to_string(), extra: vec![] },
            },
            "GET" => {
                let id = ci.lock().unwrap().unwrap_or(0);
                StreamResp::Plain {
                    status: 200,
                    content_type: "text/event-stream",
                    body: result_sse(id),
                    extra: vec![],
                }
            }
            _ => StreamResp::Close,
        }
    });
    let client = connect_to(&stub.url("/mcp"), 10_000, None).await.expect("connect");
    let out = client.call_tool("echo", json!({})).await.expect("resumed");
    assert_eq!(out["content"][0]["text"], "resumed", "{out:?}");
    assert_eq!(call_count.load(Ordering::SeqCst), 1, "tools/call 不得重送");
    assert_eq!(stub.count_get(), 1, "應只發一次接續 GET");
    let seen = stub.seen();
    let gets: Vec<&StreamReq> = seen.iter().filter(|r| r.method == "GET").collect();
    assert_eq!(gets[0].header("Last-Event-ID"), Some("e1"));
    assert_eq!(gets[0].header("Mcp-Session-Id"), Some("sess-1"));
    let (_, post_instant) = last_call(&stub.seen()).expect("tools/call POST");
    assert!(
        gets[0].instant >= post_instant + Duration::from_millis(300),
        "間隔應 >= 300ms: post={:?} get={:?}",
        post_instant,
        gets[0].instant
    );
}

/// #2：沒有 `id` 就斷線，不發 GET；錯誤說明結果不明；`tools/call` 1 次。
#[tokio::test]
async fn no_id_no_get_outcome_unknown() {
    let call_count = Arc::new(AtomicUsize::new(0));
    let cc = call_count.clone();
    let stub = StreamStub::start(move |req: &StreamReq| {
        match req.method.as_str() {
            "POST" => match req.rpc_method().as_str() {
                "initialize" => init_resp(req),
                "notifications/initialized" => notif_resp(),
                "tools/call" => {
                    cc.fetch_add(1, Ordering::SeqCst);
                    // 串流已開始但沒有 id，隨即斷線（對照：#1 只多了 id）。
                    StreamResp::Sse { segments: vec!["retry: 300\ndata: {}\n\n".into()], delay: Duration::ZERO }
                }
                _ => StreamResp::Plain { status: 200, content_type: "application/json", body: json!({}).to_string(), extra: vec![] },
            },
            _ => StreamResp::Close,
        }
    });
    let client = connect_to(&stub.url("/mcp"), 10_000, None).await.expect("connect");
    let err = client.call_tool("echo", json!({})).await.err().expect("fail");
    let msg = format!("{err:#}");
    assert!(msg.contains("The outcome is unknown"), "{msg}");
    assert_eq!(call_count.load(Ordering::SeqCst), 1, "tools/call 只送一次");
    assert_eq!(stub.count_get(), 0, "沒有 id 不得發 GET");
}

/// #3：接續的 GET 回 404：`tools/call` 1 次、`initialize` 1 次；錯誤說明結果不明。
#[tokio::test]
async fn resume_get_404_gives_up_without_reinit() {
    let init_count = Arc::new(AtomicUsize::new(0));
    let ic = init_count.clone();
    let call_count = Arc::new(AtomicUsize::new(0));
    let cc = call_count.clone();
    let stub = StreamStub::start(move |req: &StreamReq| {
        match req.method.as_str() {
            "POST" => match req.rpc_method().as_str() {
                "initialize" => {
                    ic.fetch_add(1, Ordering::SeqCst);
                    init_resp(req)
                }
                "notifications/initialized" => notif_resp(),
                "tools/call" => {
                    cc.fetch_add(1, Ordering::SeqCst);
                    StreamResp::Sse { segments: vec!["id: e1\nretry: 50\n\n".into()], delay: Duration::ZERO }
                }
                _ => StreamResp::Plain { status: 200, content_type: "application/json", body: json!({}).to_string(), extra: vec![] },
            },
            "GET" => StreamResp::Plain { status: 404, content_type: "text/plain", body: "gone".into(), extra: vec![] },
            _ => StreamResp::Close,
        }
    });
    let client = connect_to(&stub.url("/mcp"), 10_000, None).await.expect("connect");
    let err = client.call_tool("echo", json!({})).await.err().expect("fail");
    let msg = format!("{err:#}");
    assert!(msg.contains("The outcome is unknown"), "{msg}");
    assert_eq!(init_count.load(Ordering::SeqCst), 1, "404 不得重新初始化");
    assert_eq!(call_count.load(Ordering::SeqCst), 1, "tools/call 不得重送");
    assert_eq!(stub.count_get(), 1, "應只發一次接續 GET");
}

/// #4：每次接續都沒有新 id，GET 恰好 5 次後失敗。
#[tokio::test]
async fn no_new_id_five_gets_then_fail() {
    let call_count = Arc::new(AtomicUsize::new(0));
    let cc = call_count.clone();
    let stub = StreamStub::start(move |req: &StreamReq| {
        match req.method.as_str() {
            "POST" => match req.rpc_method().as_str() {
                "initialize" => init_resp(req),
                "notifications/initialized" => notif_resp(),
                "tools/call" => {
                    cc.fetch_add(1, Ordering::SeqCst);
                    StreamResp::Sse { segments: vec!["id: e1\nretry: 50\n\n".into()], delay: Duration::ZERO }
                }
                _ => StreamResp::Plain { status: 200, content_type: "application/json", body: json!({}).to_string(), extra: vec![] },
            },
            "GET" => StreamResp::Plain {
                status: 200,
                content_type: "text/event-stream",
                body: "id: e1\nretry: 50\n\n".into(), // 同一個 id，不是新 id
                extra: vec![],
            },
            _ => StreamResp::Close,
        }
    });
    let client = connect_to(&stub.url("/mcp"), 10_000, None).await.expect("connect");
    let err = client.call_tool("echo", json!({})).await.err().expect("fail");
    let msg = format!("{err:#}");
    assert!(msg.contains("The outcome is unknown"), "{msg}");
    assert_eq!(call_count.load(Ordering::SeqCst), 1, "tools/call 只送一次");
    assert_eq!(stub.count_get(), 5, "連續 5 次無新 id 後放棄");
}

/// #5：分 7 段、每段都有新 id，成功（證明會重新計數）。
#[tokio::test]
async fn each_segment_new_id_resets_count() {
    let get_count = Arc::new(AtomicUsize::new(0));
    let gc = get_count.clone();
    let call_count = Arc::new(AtomicUsize::new(0));
    let cc = call_count.clone();
    let call_id = Arc::new(Mutex::new(None::<u64>));
    let ci = call_id.clone();
    let stub = StreamStub::start(move |req: &StreamReq| {
        match req.method.as_str() {
            "POST" => match req.rpc_method().as_str() {
                "initialize" => init_resp(req),
                "notifications/initialized" => notif_resp(),
                "tools/call" => {
                    cc.fetch_add(1, Ordering::SeqCst);
                    *ci.lock().unwrap() = req.rpc()["id"].as_u64();
                    StreamResp::Sse { segments: vec!["id: e1\nretry: 50\n\n".into()], delay: Duration::ZERO }
                }
                _ => StreamResp::Plain { status: 200, content_type: "application/json", body: json!({}).to_string(), extra: vec![] },
            },
            "GET" => {
                let n = gc.fetch_add(1, Ordering::SeqCst) + 1;
                if n == 7 {
                    // 第 7 段送回結果。
                    let id = ci.lock().unwrap().unwrap_or(0);
                    return StreamResp::Plain { status: 200, content_type: "text/event-stream", body: result_sse(id), extra: vec![] };
                }
                // 前 6 段各送一個新 id，不送結果。
                StreamResp::Plain { status: 200, content_type: "text/event-stream", body: format!("id: e{}\nretry: 50\n\n", n + 1), extra: vec![] }
            }
            _ => StreamResp::Close,
        }
    });
    let client = connect_to(&stub.url("/mcp"), 10_000, None).await.expect("connect");
    let out = client.call_tool("echo", json!({})).await.expect("resumed");
    assert_eq!(out["content"][0]["text"], "resumed", "{out:?}");
    assert_eq!(call_count.load(Ordering::SeqCst), 1, "tools/call 只送一次");
    assert_eq!(get_count.load(Ordering::SeqCst), 7, "7 個新 id 應重新計數並成功");
}

/// #6：接續期間超過 `timeout`，準時失敗並送出 `notifications/cancelled`。
#[tokio::test]
async fn resume_timeout_sends_cancelled() {
    let call_count = Arc::new(AtomicUsize::new(0));
    let cc = call_count.clone();
    let stub = StreamStub::start(move |req: &StreamReq| {
        match req.method.as_str() {
            "POST" => match req.rpc_method().as_str() {
                "initialize" => init_resp(req),
                "notifications/initialized" => notif_resp(),
                "notifications/cancelled" => notif_resp(),
                "tools/call" => {
                    cc.fetch_add(1, Ordering::SeqCst);
                    StreamResp::Sse { segments: vec!["id: e1\nretry: 100\n\n".into()], delay: Duration::ZERO }
                }
                _ => StreamResp::Plain { status: 200, content_type: "application/json", body: json!({}).to_string(), extra: vec![] },
            },
            "GET" => StreamResp::Hold, // 接續 GET 長時間不回應，超過 timeout
            _ => StreamResp::Close,
        }
    });
    let client = connect_to(&stub.url("/mcp"), 1_500, None).await.expect("connect");
    let started = Instant::now();
    let err = client.call_tool("echo", json!({})).await.err().expect("timeout");
    let elapsed = started.elapsed();
    assert!(elapsed >= Duration::from_millis(1_400) && elapsed < Duration::from_secs(5), "應準時失敗：{elapsed:?}");
    assert_eq!(stub.count_get(), 1, "逾時應發生在接續期間");
    let msg = format!("{err:#}");
    assert!(msg.contains("timed out"), "{msg}");
    assert_eq!(call_count.load(Ordering::SeqCst), 1, "tools/call 只送一次");
    // 等待取消通知送到 stub。
    let mut found = false;
    for _ in 0..200 {
        if stub.seen().iter().any(|r| r.method == "POST" && r.rpc_method() == "notifications/cancelled") {
            found = true;
            break;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    assert!(found, "應送出 notifications/cancelled");
}

/// 工具呼叫回 `call`（SSE 一段後關閉）、接續的 GET 回 `get` 的 stub。
fn stub_with(call: impl Fn(u64) -> String + Send + Sync + 'static, get: impl Fn(u64) -> StreamResp + Send + Sync + 'static) -> StreamStub {
    let call_id = AtomicUsize::new(0);
    StreamStub::start(move |req: &StreamReq| match (req.method.as_str(), req.rpc_method().as_str()) {
        ("GET", _) => get(call_id.load(Ordering::SeqCst) as u64),
        (_, "initialize") => init_resp(req),
        (_, "tools/call") => {
            let id = req.rpc()["id"].as_u64().unwrap();
            call_id.store(id as usize, Ordering::SeqCst);
            StreamResp::Sse { segments: vec![call(id)], delay: Duration::ZERO }
        }
        _ => notif_resp(),
    })
}

fn sse_body(body: String) -> StreamResp {
    StreamResp::Plain { status: 200, content_type: "text/event-stream", body, extra: vec![] }
}

/// 事件 id 含不能放進標頭的控制字元：不接續、不 panic；對照：非 ASCII 的 id 可以接續。
#[tokio::test]
async fn event_id_that_cannot_be_a_header_gives_up() {
    let bad = stub_with(|_| "id: a\u{1}b\nretry: 100\n\n".into(), |id| sse_body(result_sse(id)));
    let client = connect_to(&bad.url("/mcp"), 10_000, None).await.expect("connect");
    let msg = format!("{:#}", client.call_tool("echo", json!({})).await.unwrap_err());
    assert!(msg.contains("The outcome is unknown"), "{msg}");
    assert_eq!(bad.count_get(), 0);

    let good = stub_with(|_| "id: 事件\nretry: 100\n\n".into(), |id| sse_body(result_sse(id)));
    let client = connect_to(&good.url("/mcp"), 10_000, None).await.expect("connect");
    client.call_tool("echo", json!({})).await.expect("resumed");
    assert_eq!(good.count_get(), 1);
}

/// 接續的 GET 沒有回應時也受閒置上限限制，不會一直等到工具逾時。
#[tokio::test]
async fn resume_is_limited_by_idle_timeout() {
    let stub = stub_with(|_| "id: e1\nretry: 100\n\n".into(), |_| StreamResp::Hold);
    let client = connect_to(&stub.url("/mcp"), 30_000, Some(500)).await.expect("connect");
    let msg = format!("{:#}", client.call_tool("echo", json!({})).await.unwrap_err());
    assert!(msg.contains("sent no response or progress for 500 ms"), "{msg}");
    assert_eq!(stub.count_get(), 1);
}

/// 同一段資料中，回應後面的 `list_changed` 不能漏掉；對照：沒有通知時旗標為假。
#[tokio::test]
async fn notification_after_the_reply_in_one_chunk_is_kept() {
    const CHANGED: &str = "data: {\"jsonrpc\":\"2.0\",\"method\":\"notifications/tools/list_changed\"}\n\n";
    for (tail, expected) in [(CHANGED, true), ("", false)] {
        let stub = stub_with(move |id| result_sse(id) + tail, |_| StreamResp::Close);
        let client = connect_to(&stub.url("/mcp"), 10_000, None).await.expect("connect");
        client.call_tool("echo", json!({})).await.expect("reply");
        assert_eq!(client.take_tools_changed(), expected, "tail={tail:?}");
    }
}
