//! D-098（REQ-261 FR-261-07）：`McpClient::subscribe_event` 的 `events/poll` 輪詢與 stdio 的 `events/stream` 推送。
//!
//! 假伺服器 `d098_stream_server.py` 的 argv[1] 決定行為，argv[2] 是紀錄檔。
//! 每個情境用自己的 tempdir，紀錄才不會混在一起。

use oh_my_moda_config::mcp::McpConfig;
use oh_my_moda_mcp::{McpClient, EventUpdate, McpTimeouts};
use serde_json::{json, Value};
use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

const SERVER: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/d098_stream_server.py");

fn timeouts() -> McpTimeouts {
    McpTimeouts { startup: Duration::from_secs(10), request: Duration::from_secs(10), tool_call: Duration::from_secs(10), idle: None, stdio_idle: None }
}

async fn connect(entry: Value) -> McpClient {
    let config = McpConfig::from_str(&json!({"mcpServers": {"ev": entry}}).to_string()).unwrap();
    McpClient::connect("ev", config.server("ev").unwrap(), timeouts(), None).await.expect("連線")
}

async fn stdio(mode: &str, log: &Path) -> McpClient {
    connect(json!({"command": "python3", "args": ["-I", SERVER, mode, log.to_str().unwrap()], "env": {}})).await
}

/// 伺服器收到的 `events/poll` 請求。
fn poll_requests(log: &Path) -> Vec<Value> {
    let lines = std::fs::read_to_string(log).expect("伺服器的紀錄檔");
    let all: Vec<Value> = lines.lines().filter_map(|l| serde_json::from_str(l).ok()).collect();
    assert!(!all.is_empty(), "伺服器沒有收到任何請求");
    all.into_iter().filter(|r| r["method"] == "events/poll").collect()
}

/// 伺服器收到的全部 `events/` 請求。
fn event_requests(log: &Path) -> Vec<Value> {
    let lines = std::fs::read_to_string(log).expect("伺服器的紀錄檔");
    let all: Vec<Value> = lines.lines().filter_map(|l| serde_json::from_str(l).ok()).collect();
    assert!(!all.is_empty(), "伺服器沒有收到任何請求");
    all.into_iter().filter(|r| r["method"].as_str().is_some_and(|m| m.starts_with("events/"))).collect()
}

/// 收到的 `at` 時間戳（秒）。
fn at_times(requests: &[Value]) -> Vec<f64> {
    requests.iter().map(|r| r["at"].as_f64().unwrap()).collect()
}

#[tokio::test]
async fn poll() {
    let dir = tempfile::tempdir().unwrap();
    let log = dir.path().join("log");
    let client = Arc::new(stdio("poll", &log).await);
    let event = json!({"name": "build.finished", "delivery": ["poll"]});
    let mut rx = client.subscribe_event(&event, json!({"repo": "x"}));

    let u1 = tokio::time::timeout(Duration::from_secs(15), rx.recv()).await.expect("Active").expect("訂閱確認");
    assert!(matches!(u1, EventUpdate::Active), "{u1:?}");

    let u2 = tokio::time::timeout(Duration::from_secs(15), rx.recv()).await.expect("a").expect("事件 a");
    assert_eq!(
        u2,
        EventUpdate::Event(serde_json::json!({
            "eventId": "a",
            "name": "build.finished",
            "timestamp": "2026-12-31T00:00:00Z",
            "data": {"name": "build.finished", "id": "a"},
        })),
        "{u2:?}"
    );

    let u3 = tokio::time::timeout(Duration::from_secs(15), rx.recv()).await.expect("Gap").expect("Gap");
    assert!(matches!(u3, EventUpdate::Gap), "{u3:?}");

    let u4 = tokio::time::timeout(Duration::from_secs(15), rx.recv()).await.expect("b").expect("事件 b");
    assert_eq!(
        u4,
        EventUpdate::Event(serde_json::json!({
            "eventId": "b",
            "name": "build.finished",
            "timestamp": "2026-12-31T00:00:00Z",
            "data": {"name": "build.finished", "id": "b"},
        })),
        "{u4:?}"
    );

    // 重複的 a 不出現：前四個 update 的 eventId
    let ids: Vec<&str> = [&u1, &u2, &u3, &u4]
        .iter()
        .filter_map(|u| match u {
            EventUpdate::Event(e) => e["eventId"].as_str(),
            _ => None,
        })
        .collect();
    assert_eq!(ids, ["a", "b"], "重複的 a 不應出現：{ids:?}");

    // 前四次請求的 cursor 依序是 null、p1、p2、p3，arguments 都相同
    // 第 3 次頁面沒有 hasMore，page.wait 用 nextPollMs（預設 30 秒），等第 4 次請求送出。
    for _ in 0..50 {
        if poll_requests(&log).len() >= 4 {
            break;
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    let requests = poll_requests(&log);
    assert!(requests.len() >= 4, "{requests:?}");
    for i in 0..4 {
        assert_eq!(requests[i]["params"]["name"], "build.finished", "第 {i} 次 name");
        assert_eq!(requests[i]["params"]["arguments"], json!({"repo": "x"}), "第 {i} 次 arguments");
    }
    assert!(requests[0]["params"]["cursor"].is_null(), "第 1 次 cursor");
    assert_eq!(requests[1]["params"]["cursor"], "p1", "第 2 次 cursor");
    assert_eq!(requests[2]["params"]["cursor"], "p2", "第 3 次 cursor");
    assert_eq!(requests[3]["params"]["cursor"], "p3", "第 4 次 cursor");

    let at = at_times(&requests);
    assert!(at[1] - at[0] >= 0.9, "第 1 與第 2 次相差至少 0.9 秒：{at:?}");
    assert!(at[2] - at[1] < 1.0, "第 2 與第 3 次相差小於 1 秒：{at:?}");
}

/// `poll_reject`：第 2 次 poll 回 -32024 → Stopped("Access revoked")，之後不再請求。
#[tokio::test]
async fn poll_reject() {
    let dir = tempfile::tempdir().unwrap();
    let log = dir.path().join("log");
    let client = Arc::new(stdio("poll_reject", &log).await);
    let event = json!({"name": "build.finished", "delivery": ["poll"]});
    let mut rx = client.subscribe_event(&event, json!({}));

    let u1 = tokio::time::timeout(Duration::from_secs(15), rx.recv()).await.expect("Active").expect("Active");
    assert!(matches!(u1, EventUpdate::Active), "{u1:?}");

    let u2 = tokio::time::timeout(Duration::from_secs(15), rx.recv()).await.expect("Stopped").expect("Stopped");
    match &u2 {
        EventUpdate::Stopped(msg) => assert!(msg.contains("Access revoked"), "{msg}"),
        other => panic!("期待 Stopped，得到 {other:?}"),
    }

    // 之後 channel 已關閉
    let result = tokio::time::timeout(Duration::from_secs(5), rx.recv()).await;
    assert!(result.is_ok(), "recv 應該立刻回傳 None");
    assert!(result.unwrap().is_none(), "channel 應已關閉");

    // 等 2.5 秒，紀錄中仍只有 2 次 events/poll
    tokio::time::sleep(Duration::from_secs_f64(2.5)).await;
    let requests = poll_requests(&log);
    assert_eq!(requests.len(), 2, "{requests:?}");
}

/// `poll_flaky`：前兩次錯誤重試，第三次成功，第四次有事件。中間沒有 Error 或 Stopped。
#[tokio::test]
async fn poll_flaky() {
    let dir = tempfile::tempdir().unwrap();
    let log = dir.path().join("log");
    let client = Arc::new(stdio("poll_flaky", &log).await);
    let event = json!({"name": "build.finished", "delivery": ["poll"]});
    let mut rx = client.subscribe_event(&event, json!({}));

    let u1 = tokio::time::timeout(Duration::from_secs(15), rx.recv()).await.expect("Active").expect("Active");
    assert!(matches!(u1, EventUpdate::Active), "{u1:?}");

    let u2 = tokio::time::timeout(Duration::from_secs(15), rx.recv()).await.expect("a").expect("事件 a");
    assert!(matches!(u2, EventUpdate::Event(ref e) if e["eventId"] == "a"), "{u2:?}");

    // 3 秒內沒有內容，也沒有結束。
    let result = tokio::time::timeout(Duration::from_secs(3), rx.recv()).await;
    assert!(result.is_err(), "3 秒內不應有內容，也不應結束：{result:?}");
}

/// `poll_down`：每次都回 -32603，連續 5 次後 Stopped，紀錄剛好 5 次。
#[tokio::test]
async fn poll_down() {
    let dir = tempfile::tempdir().unwrap();
    let log = dir.path().join("log");
    let client = Arc::new(stdio("poll_down", &log).await);
    let event = json!({"name": "build.finished", "delivery": ["poll"]});
    let mut rx = client.subscribe_event(&event, json!({}));

    let u = tokio::time::timeout(Duration::from_secs(40), rx.recv()).await.expect("Stopped").expect("Stopped");
    match &u {
        EventUpdate::Stopped(msg) => assert!(msg.contains("UpstreamError"), "{msg}"),
        other => panic!("期待 Stopped，得到 {other:?}"),
    }

    let requests = poll_requests(&log);
    assert_eq!(requests.len(), 5, "{requests:?}");
}

/// 等到伺服器收到 `n` 次 `events/poll`。
async fn wait_polls(log: &Path, n: usize) {
    for _ in 0..200 {
        if poll_requests(log).len() >= n {
            return;
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    panic!("20 秒內沒有 {n} 次 events/poll：{:?}", event_requests(log));
}

/// 丟棄 `Receiver` 後不再輪詢。對照：丟棄前輪詢持續進行。
#[tokio::test]
async fn drop_receiver_stops_polling() {
    let dir = tempfile::tempdir().unwrap();
    let log = dir.path().join("log");
    let client = Arc::new(stdio("poll", &log).await);
    let rx = client.subscribe_event(&json!({"name": "build.finished", "delivery": ["poll"]}), json!({}));
    wait_polls(&log, 5).await;
    drop(rx);
    tokio::time::sleep(Duration::from_millis(2500)).await;
    let before = poll_requests(&log).len();
    tokio::time::sleep(Duration::from_millis(2500)).await;
    assert_eq!(poll_requests(&log).len(), before, "丟棄後仍在輪詢");
}

/// 等待重試（第 4 次失敗後要等 8 秒）時不持有連線：丟棄 `client` 後 1 秒內釋放。
#[tokio::test]
async fn subscription_does_not_keep_client_alive() {
    let dir = tempfile::tempdir().unwrap();
    let log = dir.path().join("log");
    let client = Arc::new(stdio("poll_down", &log).await);
    let weak = Arc::downgrade(&client);
    let _rx = client.subscribe_event(&json!({"name": "build.finished", "delivery": ["poll"]}), json!({}));
    wait_polls(&log, 4).await;
    drop(client);
    for _ in 0..20 {
        if weak.upgrade().is_none() {
            return;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    panic!("1 秒內沒有釋放連線");
}

/// 伺服器行程結束後，訂閱以 `disconnected` 停止，不會重試到用完次數。
#[tokio::test]
async fn a_disconnected_server_stops_the_subscription() {
    let dir = tempfile::tempdir().unwrap();
    let log = dir.path().join("log");
    let client = Arc::new(stdio("poll", &log).await);
    let mut rx = client.subscribe_event(&json!({"name": "build.finished", "delivery": ["poll"]}), json!({}));
    wait_polls(&log, 1).await;
    client.shutdown().await;
    let stopped = tokio::time::timeout(Duration::from_secs(10), async {
        while let Some(update) = rx.recv().await {
            if let EventUpdate::Stopped(reason) = update {
                return reason;
            }
        }
        panic!("沒有收到 Stopped");
    });
    let reason = stopped.await.expect("10 秒內停止");
    assert!(reason.contains("disconnected"), "{reason}");
}

/// `delivery` 只有 `webhook` 或沒有 `delivery`：只收到 Stopped，不送任何 events/ 請求。
#[tokio::test]
async fn no_poll_delivery() {
    for delivery in [json!(["webhook"]), Value::Null] {
        let dir = tempfile::tempdir().unwrap();
        let log = dir.path().join("log");
        let client = Arc::new(stdio("poll", &log).await);
        let mut event = json!({"name": "build.finished"});
        if delivery != Value::Null {
            event.as_object_mut().unwrap().insert("delivery".to_string(), delivery);
        }
        let mut rx = client.subscribe_event(&event, json!({}));

        let u = tokio::time::timeout(Duration::from_secs(15), rx.recv()).await.expect("Stopped").expect("Stopped");
        match &u {
            EventUpdate::Stopped(msg) => assert!(msg.contains("neither push nor poll delivery"), "{msg}"),
            other => panic!("期待 Stopped，得到 {other:?}"),
        }

        // 不應有任何 events/ 請求
        let requests = event_requests(&log);
        assert!(requests.is_empty(), "不應有 events/ 請求：{requests:?}");
    }
}

/// 伺服器收到的 `method` 訊息。
fn received(log: &Path, method: &str) -> Vec<Value> {
    let lines = std::fs::read_to_string(log).expect("伺服器的紀錄檔");
    let all: Vec<Value> = lines.lines().filter_map(|l| serde_json::from_str(l).ok()).collect();
    assert!(!all.is_empty(), "伺服器沒有收到任何訊息");
    all.into_iter().filter(|r| r["method"] == method).collect()
}

/// 等到伺服器收到 `n` 個 `method`，最多 20 秒。
async fn wait_received(log: &Path, method: &str, n: usize) -> Vec<Value> {
    for _ in 0..200 {
        let found = received(log, method);
        if found.len() >= n {
            return found;
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    panic!("20 秒內沒有 {n} 個 {method}：{:?}", received(log, method));
}

/// 訂閱支援推送與輪詢的事件；兩種都有時用推送。
fn push_event(client: &Arc<McpClient>, name: &str, arguments: Value) -> tokio::sync::mpsc::Receiver<EventUpdate> {
    client.subscribe_event(&json!({"name": name, "delivery": ["push", "poll"]}), arguments)
}

async fn next(rx: &mut tokio::sync::mpsc::Receiver<EventUpdate>) -> EventUpdate {
    tokio::time::timeout(Duration::from_secs(15), rx.recv()).await.expect("15 秒內應有內容").expect("訂閱不應結束")
}

/// 事件的 `eventId`；其他內容回它的 `Debug` 文字，比對失敗時看得出是什麼。
fn event_id(update: &EventUpdate) -> String {
    match update {
        EventUpdate::Event(e) => e["eventId"].as_str().unwrap_or_default().to_string(),
        other => format!("{other:?}"),
    }
}

fn stopped(update: EventUpdate) -> String {
    match update {
        EventUpdate::Stopped(reason) => reason,
        other => panic!("期待 Stopped，得到 {other:?}"),
    }
}

/// 完整的一次推送；丟棄 `Receiver` 後送出取消。
#[tokio::test]
async fn push() {
    let dir = tempfile::tempdir().unwrap();
    let log = dir.path().join("log");
    let client = Arc::new(stdio("push", &log).await);
    let mut rx = push_event(&client, "build.finished", json!({"repo": "x"}));

    assert_eq!(next(&mut rx).await, EventUpdate::Active);
    // 重複的 e1 不出現；內容沒有 cursor 與 _meta。
    for id in ["e1", "e2"] {
        let expected = json!({
            "eventId": id,
            "name": "build.finished",
            "timestamp": "2026-12-31T00:00:00Z",
            "data": {"name": "build.finished", "id": id},
        });
        assert_eq!(next(&mut rx).await, EventUpdate::Event(expected));
    }
    let update = next(&mut rx).await;
    assert!(matches!(&update, EventUpdate::Error(text) if text.contains("UpstreamError")), "{update:?}");

    let requests = received(&log, "events/stream");
    assert_eq!(requests.len(), 1, "{requests:?}");
    let params = &requests[0]["params"];
    assert_eq!(params["name"], "build.finished");
    assert_eq!(params.get("cursor"), Some(&Value::Null), "{params}");
    assert_eq!(params["arguments"], json!({"repo": "x"}));
    assert!(params["_meta"].is_object(), "{params}");
    assert!(received(&log, "events/poll").is_empty(), "有推送時不應輪詢");
    assert!(received(&log, "notifications/cancelled").is_empty(), "丟棄之前不應取消");

    drop(rx);
    let cancelled = wait_received(&log, "notifications/cancelled", 1).await;
    assert_eq!(cancelled[0]["params"]["requestId"], requests[0]["id"], "{cancelled:?}");
}

/// 伺服器拒絕或終止後不重新訂閱，也不送取消。對照：`push_reopen`。
async fn ends_for_good(mode: &str, confirmed: bool, reason: &str) {
    let dir = tempfile::tempdir().unwrap();
    let log = dir.path().join("log");
    let client = Arc::new(stdio(mode, &log).await);
    let mut rx = push_event(&client, "build.finished", json!({}));
    if confirmed {
        assert_eq!(next(&mut rx).await, EventUpdate::Active);
    }
    let text = stopped(next(&mut rx).await);
    assert!(text.contains(reason), "{text}");
    assert_eq!(rx.recv().await, None);
    tokio::time::sleep(Duration::from_millis(2500)).await;
    assert_eq!(received(&log, "events/stream").len(), 1);
    assert!(received(&log, "notifications/cancelled").is_empty());
}

#[tokio::test]
async fn push_reject() {
    ends_for_good("reject", false, "Forbidden").await;
}

#[tokio::test]
async fn push_terminated() {
    ends_for_good("terminated", true, "Access revoked").await;
}

/// 伺服器正常結束後，帶心跳更新的位置重新訂閱；只有一個 `Active`，第二次的 `e1` 不出現。
#[tokio::test]
async fn push_reopen() {
    let dir = tempfile::tempdir().unwrap();
    let log = dir.path().join("log");
    let client = Arc::new(stdio("reopen", &log).await);
    let mut rx = push_event(&client, "build.finished", json!({}));
    assert_eq!(next(&mut rx).await, EventUpdate::Active);
    assert_eq!(event_id(&next(&mut rx).await), "e1");
    assert_eq!(next(&mut rx).await, EventUpdate::Gap);
    assert_eq!(event_id(&next(&mut rx).await), "e3");
    let requests = received(&log, "events/stream");
    assert_eq!(requests.len(), 2, "{requests:?}");
    assert_eq!(requests[1]["params"]["cursor"], "c2", "{requests:?}");
    assert!(received(&log, "notifications/cancelled").is_empty(), "伺服器已結束的訂閱不用取消");
}

/// 伺服器不提供位置：重新訂閱的 `cursor` 是 `null`，不回報 `Gap`。
#[tokio::test]
async fn push_no_cursor() {
    let dir = tempfile::tempdir().unwrap();
    let log = dir.path().join("log");
    let client = Arc::new(stdio("no_cursor", &log).await);
    let mut rx = push_event(&client, "build.finished", json!({}));
    assert_eq!(next(&mut rx).await, EventUpdate::Active);
    assert_eq!(event_id(&next(&mut rx).await), "e1");
    assert_eq!(event_id(&next(&mut rx).await), "e2");
    let requests = received(&log, "events/stream");
    assert_eq!(requests.len(), 2, "{requests:?}");
    assert_eq!(requests[1]["params"].get("cursor"), Some(&Value::Null), "{requests:?}");
}

/// 一直沒有確認就結束：5 次後停止。
#[tokio::test]
async fn push_never_confirmed() {
    let dir = tempfile::tempdir().unwrap();
    let log = dir.path().join("log");
    let client = Arc::new(stdio("no_confirm", &log).await);
    let mut rx = push_event(&client, "build.finished", json!({}));
    let update = tokio::time::timeout(Duration::from_secs(40), rx.recv()).await.expect("40 秒內停止").expect("Stopped");
    let text = stopped(update);
    assert!(text.contains("without confirming"), "{text}");
    assert_eq!(received(&log, "events/stream").len(), 5);
}

#[tokio::test]
async fn push_crash() {
    let dir = tempfile::tempdir().unwrap();
    let log = dir.path().join("log");
    let client = Arc::new(stdio("crash", &log).await);
    let mut rx = push_event(&client, "build.finished", json!({}));
    assert_eq!(next(&mut rx).await, EventUpdate::Active);
    let text = stopped(next(&mut rx).await);
    assert!(text.contains("disconnected"), "{text}");
}

/// 同一個連線的兩個訂閱各自只收到自己的事件，`eventId` 相同也都會收到。
#[tokio::test]
async fn push_two_subscriptions() {
    let dir = tempfile::tempdir().unwrap();
    let log = dir.path().join("log");
    let client = Arc::new(stdio("echo", &log).await);
    let mut first = push_event(&client, "echo.a", json!({}));
    let mut second = push_event(&client, "echo.b", json!({}));
    for (rx, name) in [(&mut first, "echo.a"), (&mut second, "echo.b")] {
        assert_eq!(next(rx).await, EventUpdate::Active);
        let update = next(rx).await;
        assert_eq!(event_id(&update), "same-id");
        assert!(matches!(&update, EventUpdate::Event(e) if e["data"]["name"] == name), "{name}: {update:?}");
        let more = tokio::time::timeout(Duration::from_secs(1), rx.recv()).await;
        assert!(more.is_err(), "{name} 只應有一個事件：{more:?}");
    }
}

/// 伺服器一直沒有回應訂閱：不逾時，也不影響工具呼叫。
#[tokio::test]
async fn push_silent() {
    let dir = tempfile::tempdir().unwrap();
    let log = dir.path().join("log");
    let client = Arc::new(stdio("silent", &log).await);
    let mut rx = push_event(&client, "build.finished", json!({}));
    wait_received(&log, "events/stream", 1).await;
    client.call_tool("echo", json!({})).await.expect("工具呼叫");
    let update = tokio::time::timeout(Duration::from_secs(3), rx.recv()).await;
    assert!(update.is_err(), "不應有內容，也不應結束：{update:?}");
}

/// 呼叫端沒有讀取時，大量事件不會卡住工具呼叫；之後取消舊的訂閱並重新訂閱。
#[tokio::test]
async fn push_flood_does_not_block_tools() {
    let dir = tempfile::tempdir().unwrap();
    let log = dir.path().join("log");
    let client = Arc::new(stdio("flood", &log).await);
    let mut rx = push_event(&client, "build.finished", json!({}));
    let first = wait_received(&log, "events/stream", 1).await;
    client.call_tool("echo", json!({})).await.expect("工具呼叫");
    assert_eq!(next(&mut rx).await, EventUpdate::Active);
    let mut seen = 0;
    while event_id(&next(&mut rx).await) != "after" {
        seen += 1;
    }
    assert!((1..1000).contains(&seen), "頻道應該滿過：{seen}");
    assert_eq!(received(&log, "events/stream").len(), 2);
    let cancelled = received(&log, "notifications/cancelled");
    assert_eq!(cancelled.len(), 1, "{cancelled:?}");
    assert_eq!(cancelled[0]["params"]["requestId"], first[0]["id"]);
}

/// 訂閱不妨礙連線釋放：丟掉 `client` 後訂閱結束，不必先丟棄 `Receiver`。
#[tokio::test]
async fn push_does_not_keep_the_connection() {
    let dir = tempfile::tempdir().unwrap();
    let log = dir.path().join("log");
    let client = Arc::new(stdio("push", &log).await);
    let mut rx = push_event(&client, "build.finished", json!({}));
    assert_eq!(next(&mut rx).await, EventUpdate::Active);
    drop(client);
    let ended = tokio::time::timeout(Duration::from_secs(10), async { while rx.recv().await.is_some() {} }).await;
    assert!(ended.is_ok(), "連線釋放後訂閱應該結束");
}
