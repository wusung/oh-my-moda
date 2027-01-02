//! D-098（REQ-261 FR-261-07）：HTTP 的 `events/stream` 推送訂閱，以及 `events/*` 的請求標頭。
//!
//! 第一次重新訂閱在 1～1.5 秒後；「沒有再訂閱」的斷言都等到超過這個時間，並有會再訂閱的對照。不連外部網路。

use super::sa359_stream_stub::{StreamReq, StreamResp, StreamStub};
use oh_my_moda_config::mcp::McpConfig;
use oh_my_moda_mcp::{EventUpdate, McpClient, McpTimeouts};
use serde_json::{json, Value};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::mpsc::Receiver;

const STREAM: &str = "events/stream";
const LIST: &str = "events/list";
const NAME: &str = "build.finished";
/// 超過第一次重新訂閱的間隔。
const PAST_FIRST_RETRY: Duration = Duration::from_millis(2500);

fn body(status: u16, body: Value) -> StreamResp {
    StreamResp::Plain { status, content_type: "application/json", body: body.to_string(), extra: vec![] }
}

fn result(req: &StreamReq, result: Value) -> StreamResp {
    body(200, json!({"jsonrpc": "2.0", "id": req.rpc()["id"], "result": result}))
}

fn error(req: &StreamReq, status: u16, code: i64, message: &str) -> StreamResp {
    body(status, json!({"jsonrpc": "2.0", "id": req.rpc()["id"], "error": {"code": code, "message": message}}))
}

/// 一則 `notifications/events/<kind>`，帶這次訂閱的 id。
fn note(req: &StreamReq, kind: &str, params: Value) -> String {
    note_for(&req.rpc()["id"], kind, params)
}

fn note_for(id: &Value, kind: &str, mut params: Value) -> String {
    params["_meta"] = json!({"io.modelcontextprotocol/subscriptionId": id});
    format!("data: {}\n\n", json!({"jsonrpc": "2.0", "method": format!("notifications/events/{kind}"), "params": params}))
}

fn active(req: &StreamReq, heartbeat_ms: u64) -> String {
    note(req, "active", json!({"cursor": "c0", "heartbeatMs": heartbeat_ms}))
}

fn occurrence(id: &str) -> Value {
    json!({"eventId": id, "name": NAME, "timestamp": "2026-12-31T00:00:00Z", "data": {"n": id}})
}

fn event(req: &StreamReq, id: &str) -> String {
    let mut params = occurrence(id);
    params["cursor"] = json!(id);
    note(req, "event", params)
}

/// 送完就關閉的 SSE。
fn sse(text: String) -> StreamResp {
    StreamResp::Sse { segments: vec![text], delay: Duration::ZERO }
}

fn hold(segment: String) -> StreamResp {
    StreamResp::SseHold { segment }
}

/// 伺服器提供的事件；`region` 參數要放進 `Mcp-Param-Region`。
fn definition(name: &str, delivery: &str) -> Value {
    let region = json!({"type": "string", "x-mcp-header": "Region"});
    json!({"name": name, "delivery": [delivery], "inputSchema": {"type": "object", "properties": {"region": region}}})
}

/// 提供 `events` 的新版伺服器；第 n 次訂閱或輪詢（從 0 起）由 `reply` 回應。
fn serving(events: Value, reply: impl Fn(&StreamReq, usize) -> StreamResp + Send + Sync + 'static) -> StreamStub {
    let count = AtomicUsize::new(0);
    StreamStub::start(move |req| match req.rpc_method().as_str() {
        "server/discover" => {
            let capabilities = json!({"tools": {}, "extensions": {"io.modelcontextprotocol/events": {}}});
            result(req, json!({"supportedVersions": ["2026-07-28"], "capabilities": capabilities}))
        }
        LIST => result(req, json!({"events": events})),
        STREAM | "events/poll" => reply(req, count.fetch_add(1, Ordering::SeqCst)),
        method if method.starts_with("notifications/") => {
            StreamResp::Plain { status: 202, content_type: "text/plain", body: String::new(), extra: vec![] }
        }
        _ => error(req, 404, -32601, "stub says no"),
    })
}

fn pushing(reply: impl Fn(&StreamReq, usize) -> StreamResp + Send + Sync + 'static) -> StreamStub {
    serving(json!([definition(NAME, "push")]), reply)
}

async fn connect(stub: &StreamStub) -> Arc<McpClient> {
    let config = json!({"mcpServers": {"web": {"type": "http", "url": stub.url("/mcp")}}}).to_string();
    let config = McpConfig::from_str(&config).unwrap();
    let timeouts = McpTimeouts { startup: Duration::from_secs(10), request: Duration::from_secs(10), tool_call: Duration::from_secs(10), idle: None, stdio_idle: None };
    Arc::new(McpClient::connect("web", config.server("web").unwrap(), timeouts, None).await.expect("連線"))
}

/// 列出事件後訂閱第一個。
async fn subscribe(client: &Arc<McpClient>) -> Receiver<EventUpdate> {
    let events = client.list_events().await.expect("列出事件");
    client.subscribe_event(&events[0], json!({"region": "tw"}))
}

async fn next(rx: &mut Receiver<EventUpdate>) -> EventUpdate {
    tokio::time::timeout(Duration::from_secs(15), rx.recv()).await.expect("15 秒內要有內容").expect("訂閱不應結束")
}

async fn expect_events(rx: &mut Receiver<EventUpdate>, ids: &[&str]) {
    for id in ids {
        assert_eq!(next(rx).await, EventUpdate::Event(occurrence(id)));
    }
}

async fn stopped(rx: &mut Receiver<EventUpdate>) -> String {
    match next(rx).await {
        EventUpdate::Stopped(reason) => reason,
        other => panic!("應該停止：{other:?}"),
    }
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

fn requests(stub: &StreamStub, method: &str) -> Vec<StreamReq> {
    stub.seen().into_iter().filter(|req| req.rpc_method() == method).collect()
}

/// 確認、事件、單次錯誤依序送達；別的訂閱 id 不算。丟棄 `Receiver` 就關閉連線，不送取消通知。
#[tokio::test]
async fn delivers_events_until_the_receiver_is_dropped() {
    let stub = pushing(|req, _| {
        let failed = note(req, "error", json!({"error": {"code": -32603, "message": "UpstreamError"}}));
        let other = note_for(&json!(987_654), "event", occurrence("other"));
        hold(active(req, 60_000) + &event(req, "e1") + &other + &event(req, "e1") + &failed + &event(req, "e2"))
    });
    let client = connect(&stub).await;
    let mut rx = subscribe(&client).await;
    assert_eq!(next(&mut rx).await, EventUpdate::Active);
    expect_events(&mut rx, &["e1"]).await;
    let update = next(&mut rx).await;
    assert!(matches!(&update, EventUpdate::Error(text) if text.contains("UpstreamError")), "{update:?}");
    expect_events(&mut rx, &["e2"]).await;

    let request = &requests(&stub, STREAM)[0];
    let params = &request.rpc()["params"];
    assert_eq!((&params["name"], &params["arguments"]), (&json!(NAME), &json!({"region": "tw"})));
    assert!(params["cursor"].is_null() && params["_meta"].is_object(), "{params}");
    let headers = ["Mcp-Method", "Mcp-Name", "Mcp-Param-Region"].map(|name| request.header(name));
    assert_eq!(headers, [Some(STREAM), Some(NAME), Some("tw")]);

    assert_eq!(stub.closed(), 0, "訂閱要持續開著");
    drop(rx);
    wait_for("連線關閉", || stub.closed() == 1).await;
    tokio::time::sleep(PAST_FIRST_RETRY).await;
    assert_eq!((stub.count_rpc(STREAM), stub.count_rpc("notifications/cancelled")), (1, 0));
}

/// 不能直接放進標頭的事件名稱要編碼。
#[tokio::test]
async fn event_names_are_encoded_in_the_header() {
    let stub = serving(json!([definition("部署.完成", "push")]), |req, _| hold(active(req, 60_000)));
    let client = connect(&stub).await;
    let mut rx = subscribe(&client).await;
    assert_eq!(next(&mut rx).await, EventUpdate::Active);
    let request = &requests(&stub, STREAM)[0];
    let name = request.header("Mcp-Name").expect("Mcp-Name");
    assert!(name.starts_with("=?base64?") && name.ends_with("?="), "{name}");
}

/// 串流中斷後從最後的位置（包含心跳更新的位置）接續，只通知一次 `Active`，每次用新的 id。
#[tokio::test]
async fn reopens_from_the_last_position() {
    let stub = pushing(|req, n| match n {
        0 => sse(active(req, 60_000) + &note(req, "heartbeat", json!({"cursor": "c5"}))),
        _ => hold(active(req, 60_000) + &event(req, "e6")),
    });
    let client = connect(&stub).await;
    let mut rx = subscribe(&client).await;
    assert_eq!(next(&mut rx).await, EventUpdate::Active);
    expect_events(&mut rx, &["e6"]).await;
    let requests = requests(&stub, STREAM);
    assert_eq!(requests.len(), 2);
    assert_eq!(requests[1].rpc()["params"]["cursor"], "c5");
    assert_ne!(requests[0].rpc()["id"], requests[1].rpc()["id"]);
}

/// 超過心跳間隔的 3 倍沒有內容就重新訂閱。對照：間隔較長時維持原本的串流。
#[tokio::test]
async fn missing_heartbeats_reopen_the_stream() {
    let (short, long) = (pushing(|req, _| hold(active(req, 1_000))), pushing(|req, _| hold(active(req, 60_000))));
    let (one, two) = (connect(&short).await, connect(&long).await);
    let (mut rx, mut control) = (subscribe(&one).await, subscribe(&two).await);
    assert_eq!((next(&mut rx).await, next(&mut control).await), (EventUpdate::Active, EventUpdate::Active));
    tokio::time::sleep(Duration::from_secs(2)).await;
    assert_eq!(short.count_rpc(STREAM), 1, "還沒超過 3 倍");
    tokio::time::sleep(Duration::from_secs(4)).await;
    assert!(short.count_rpc(STREAM) >= 2);
    assert_eq!((long.count_rpc(STREAM), long.closed()), (1, 0));
}

/// 伺服器拒絕或終止時停止，不再訂閱。對照：503 與正常結束會再訂閱。
#[tokio::test]
async fn refusals_stop_and_temporary_failures_are_retried() {
    let refused = [
        ("HTTP 400", "Forbidden", pushing(|req, _| error(req, 400, -32024, "Forbidden"))),
        ("JSON 錯誤", "Forbidden", pushing(|req, _| error(req, 200, -32024, "Forbidden"))),
        ("terminated", "Revoked", pushing(|req, _| {
            hold(note(req, "terminated", json!({"error": {"code": -32024, "message": "Revoked"}})))
        })),
        ("不是 SSE", "text/html", pushing(|_, _| {
            StreamResp::Plain { status: 200, content_type: "text/html", body: "hi".into(), extra: vec![] }
        })),
    ];
    for (name, reason, stub) in &refused {
        let client = connect(stub).await;
        let mut rx = subscribe(&client).await;
        let text = stopped(&mut rx).await;
        assert!(text.contains(reason), "{name}：{text}");
        assert_eq!(rx.recv().await, None, "{name}");
        tokio::time::sleep(PAST_FIRST_RETRY).await;
        assert_eq!(stub.count_rpc(STREAM), 1, "{name}");
    }
    let retried = [
        ("503", pushing(|req, n| if n == 0 { body(503, json!({})) } else { hold(active(req, 60_000)) })),
        ("正常結束", pushing(|req, n| if n == 0 { result(req, json!({})) } else { hold(active(req, 60_000)) })),
    ];
    for (name, stub) in &retried {
        let client = connect(stub).await;
        let mut rx = subscribe(&client).await;
        assert_eq!(next(&mut rx).await, EventUpdate::Active, "{name}");
        assert_eq!(stub.count_rpc(STREAM), 2, "{name}");
    }
}

/// 參數標頭與事件定義不符：重新列出事件後立刻再訂閱，只有一次。
#[tokio::test]
async fn a_header_mismatch_lists_events_again_once() {
    let mismatch = |req: &StreamReq| error(req, 400, -32020, "HeaderMismatch");
    let stub = pushing(move |req, n| if n == 0 { mismatch(req) } else { hold(active(req, 60_000)) });
    let client = connect(&stub).await;
    let mut rx = subscribe(&client).await;
    assert_eq!(next(&mut rx).await, EventUpdate::Active);
    assert_eq!((stub.count_rpc(LIST), stub.count_rpc(STREAM)), (2, 2));

    let stub = pushing(move |req, _| mismatch(req));
    let client = connect(&stub).await;
    let mut rx = subscribe(&client).await;
    let text = stopped(&mut rx).await;
    assert!(text.contains("HeaderMismatch"), "{text}");
    tokio::time::sleep(PAST_FIRST_RETRY).await;
    assert_eq!((stub.count_rpc(LIST), stub.count_rpc(STREAM)), (2, 2));
}

/// 標註不合規格的事件不列出，其他事件照常。
#[tokio::test]
async fn events_with_invalid_annotations_are_not_listed() {
    let mut bad = definition("bad", "push");
    bad["inputSchema"]["properties"]["region"]["type"] = json!("object");
    let stub = serving(json!([bad, definition(NAME, "push")]), |req, _| hold(active(req, 60_000)));
    let events = connect(&stub).await.list_events().await.expect("列出事件");
    assert_eq!(events, [definition(NAME, "push")]);
}

/// 輪詢的請求也帶事件名稱與參數標頭。
#[tokio::test]
async fn polling_sends_the_same_headers() {
    let stub = serving(json!([definition(NAME, "poll")]), |req, _| {
        result(req, json!({"events": [occurrence("e1")], "cursor": "c1", "nextPollMs": 60_000}))
    });
    let client = connect(&stub).await;
    let mut rx = subscribe(&client).await;
    assert_eq!(next(&mut rx).await, EventUpdate::Active);
    expect_events(&mut rx, &["e1"]).await;
    let request = &requests(&stub, "events/poll")[0];
    let headers = ["Mcp-Method", "Mcp-Name", "Mcp-Param-Region"].map(|name| request.header(name));
    assert_eq!(headers, [Some("events/poll"), Some(NAME), Some("tw")]);
}

/// 訂閱不會讓連線一直存在；關閉連線時訂閱停止並說明原因。
#[tokio::test]
async fn the_subscription_ends_with_the_connection() {
    let stub = pushing(|req, _| hold(active(req, 60_000)));
    let client = connect(&stub).await;
    let mut rx = subscribe(&client).await;
    assert_eq!(next(&mut rx).await, EventUpdate::Active);
    client.shutdown().await;
    let text = stopped(&mut rx).await;
    assert!(text.contains("disconnected"), "{text}");
    wait_for("連線關閉", || stub.closed() == 1).await;

    let client = connect(&stub).await;
    let mut rx = subscribe(&client).await;
    assert_eq!(next(&mut rx).await, EventUpdate::Active);
    let weak = Arc::downgrade(&client);
    drop(client);
    wait_for("釋放連線", || weak.upgrade().is_none()).await;
    wait_for("釋放後關閉串流", || stub.closed() == 2).await;
    assert_eq!(rx.recv().await, None);
}
