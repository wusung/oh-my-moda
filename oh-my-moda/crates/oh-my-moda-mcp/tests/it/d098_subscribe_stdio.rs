//! D-098（REQ-261 FR-261-07）：`McpClient::subscribe_event` 的 `events/poll` 輪詢。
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
    McpTimeouts { startup: Duration::from_secs(10), request: Duration::from_secs(10), idle: None }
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

/// 伺服器收到的 `events/stream` 請求。
fn stream_requests(log: &Path) -> Vec<Value> {
    let lines = std::fs::read_to_string(log).expect("伺服器的紀錄檔");
    let all: Vec<Value> = lines.lines().filter_map(|l| serde_json::from_str(l).ok()).collect();
    assert!(!all.is_empty(), "伺服器沒有收到任何請求");
    all.into_iter().filter(|r| r["method"] == "events/stream").collect()
}

/// 伺服器送出的 `notifications/cancelled`。
fn cancelled_requests(log: &Path) -> Vec<Value> {
    let lines = std::fs::read_to_string(log).expect("伺服器的紀錄檔");
    let all: Vec<Value> = lines.lines().filter_map(|l| serde_json::from_str(l).ok()).collect();
    all.into_iter().filter(|r| r["method"] == "notifications/cancelled").collect()
}

/// `push`：`Active`、`e1`、`e2`（重複的 `e1` 不出現），事件內容只有四欄；
/// 請求的 `cursor` 是 `null`、`arguments` 正確、有 `_meta`。
/// `drop(rx)` 後出現 `notifications/cancelled`，`requestId` 等於 `events/stream` 的 `id`。
#[tokio::test]
async fn push() {
    let dir = tempfile::tempdir().unwrap();
    let log = dir.path().join("log");
    let client = Arc::new(stdio("push", &log).await);
    let event = json!({"name": "build.finished", "delivery": ["push", "poll"]});
    let mut rx = client.subscribe_event(&event, json!({"repo": "x"}));

    let u1 = tokio::time::timeout(Duration::from_secs(15), rx.recv()).await.expect("Active").expect("Active");
    assert!(matches!(u1, EventUpdate::Active), "{u1:?}");

    let u2 = tokio::time::timeout(Duration::from_secs(15), rx.recv()).await.expect("e1").expect("事件 e1");
    assert_eq!(
        u2,
        EventUpdate::Event(serde_json::json!({
            "eventId": "e1",
            "name": "build.finished",
            "timestamp": "2026-12-31T00:00:00Z",
            "data": {"name": "build.finished", "id": "e1"},
        })),
        "{u2:?}"
    );

    // 重複的 e1 不出現：下一個新事件是 e2。
    let u3 = tokio::time::timeout(Duration::from_secs(15), rx.recv()).await.expect("e2").expect("事件 e2");
    assert_eq!(
        u3,
        EventUpdate::Event(serde_json::json!({
            "eventId": "e2",
            "name": "build.finished",
            "timestamp": "2026-12-31T00:00:00Z",
            "data": {"name": "build.finished", "id": "e2"},
        })),
        "{u3:?}"
    );

    // 請求：cursor null、arguments 正確、有 _meta。
    let requests = stream_requests(&log);
    assert!(!requests.is_empty(), "{requests:?}");
    assert!(requests[0]["params"]["cursor"].is_null(), "第 1 次 cursor");
    assert_eq!(requests[0]["params"]["arguments"], json!({"repo": "x"}), "arguments");
    assert!(requests[0]["params"]["_meta"].is_object(), "有 _meta");

    // drop(rx) 後送 notifications/cancelled，requestId 等於 events/stream 的 id。
    drop(rx);
    tokio::time::sleep(Duration::from_secs(1)).await;
    let stream_id = requests[0]["id"].clone();
    let cancelled = cancelled_requests(&log);
    assert!(
        cancelled.iter().any(|c| c["params"]["requestId"] == stream_id),
        "沒有對應的 cancelled：{cancelled:?}"
    );
}

/// `reject`：`Stopped` 含 `Forbidden`；之後只有一次 `events/stream`，沒有 `cancelled`。
#[tokio::test]
async fn push_reject() {
    let dir = tempfile::tempdir().unwrap();
    let log = dir.path().join("log");
    let client = Arc::new(stdio("reject", &log).await);
    let event = json!({"name": "build.finished", "delivery": ["push", "poll"]});
    let mut rx = client.subscribe_event(&event, json!({}));

    let u1 = tokio::time::timeout(Duration::from_secs(15), rx.recv()).await.expect("Active").expect("Active");
    assert!(matches!(u1, EventUpdate::Active), "{u1:?}");

    let u2 = tokio::time::timeout(Duration::from_secs(15), rx.recv()).await.expect("Stopped").expect("Stopped");
    match &u2 {
        EventUpdate::Stopped(msg) => assert!(msg.contains("Forbidden"), "{msg}"),
        other => panic!("期待 Stopped，得到 {other:?}"),
    }

    tokio::time::sleep(Duration::from_secs_f64(2.5)).await;
    let requests = stream_requests(&log);
    assert_eq!(requests.len(), 1, "{requests:?}");
    assert!(cancelled_requests(&log).is_empty(), "不應有 cancelled：{:?}", cancelled_requests(&log));
}

/// `terminated`：`Stopped` 含 `Access revoked`；之後只有一次 `events/stream`，沒有 `cancelled`。
#[tokio::test]
async fn push_terminated() {
    let dir = tempfile::tempdir().unwrap();
    let log = dir.path().join("log");
    let client = Arc::new(stdio("terminated", &log).await);
    let event = json!({"name": "build.finished", "delivery": ["push", "poll"]});
    let mut rx = client.subscribe_event(&event, json!({}));

    let u1 = tokio::time::timeout(Duration::from_secs(15), rx.recv()).await.expect("Active").expect("Active");
    assert!(matches!(u1, EventUpdate::Active), "{u1:?}");

    let u2 = tokio::time::timeout(Duration::from_secs(15), rx.recv()).await.expect("Stopped").expect("Stopped");
    match &u2 {
        EventUpdate::Stopped(msg) => assert!(msg.contains("Access revoked"), "{msg}"),
        other => panic!("期待 Stopped，得到 {other:?}"),
    }

    tokio::time::sleep(Duration::from_secs_f64(2.5)).await;
    let requests = stream_requests(&log);
    assert_eq!(requests.len(), 1, "{requests:?}");
    assert!(cancelled_requests(&log).is_empty(), "不應有 cancelled：{:?}", cancelled_requests(&log));
}

/// `reopen`：`Active`、`e1`、`Gap`、`e3`（一個 `Active`，第二次的 `e1` 不出現）；
/// 第 2 次請求的 `cursor` 是 `c2`（心跳更新的位置）。
#[tokio::test]
async fn push_reopen() {
    let dir = tempfile::tempdir().unwrap();
    let log = dir.path().join("log");
    let client = Arc::new(stdio("reopen", &log).await);
    let event = json!({"name": "build.finished", "delivery": ["push", "poll"]});
    let mut rx = client.subscribe_event(&event, json!({}));

    let u1 = tokio::time::timeout(Duration::from_secs(15), rx.recv()).await.expect("Active").expect("Active");
    assert!(matches!(u1, EventUpdate::Active), "{u1:?}");
    let u2 = tokio::time::timeout(Duration::from_secs(15), rx.recv()).await.expect("e1").expect("事件 e1");
    assert!(matches!(&u2, EventUpdate::Event(e) if e["eventId"] == "e1"), "{u2:?}");

    // 第 1 次請求結束（finish）→ 重新訂閱，第 2 次請求的 cursor 是 c2。
    wait_polls(&log, 2).await;
    let requests = stream_requests(&log);
    assert!(requests.len() >= 2, "{requests:?}");
    assert_eq!(requests[1]["params"]["cursor"], "c2", "第 2 次 cursor");

    let u3 = tokio::time::timeout(Duration::from_secs(15), rx.recv()).await.expect("Gap").expect("Gap");
    assert!(matches!(u3, EventUpdate::Gap), "{u3:?}");
    let u4 = tokio::time::timeout(Duration::from_secs(15), rx.recv()).await.expect("e3").expect("事件 e3");
    assert!(matches!(&u4, EventUpdate::Event(e) if e["eventId"] == "e3"), "{u4:?}");
}

/// `no_cursor`：`Active`、`e1`、`e2`，沒有 `Gap`；第 2 次請求的 `cursor` 是 `null`。
#[tokio::test]
async fn push_no_cursor() {
    let dir = tempfile::tempdir().unwrap();
    let log = dir.path().join("log");
    let client = Arc::new(stdio("no_cursor", &log).await);
    let event = json!({"name": "build.finished", "delivery": ["push", "poll"]});
    let mut rx = client.subscribe_event(&event, json!({}));

    let u1 = tokio::time::timeout(Duration::from_secs(15), rx.recv()).await.expect("Active").expect("Active");
    assert!(matches!(u1, EventUpdate::Active), "{u1:?}");
    let u2 = tokio::time::timeout(Duration::from_secs(15), rx.recv()).await.expect("e1").expect("事件 e1");
    assert!(matches!(&u2, EventUpdate::Event(e) if e["eventId"] == "e1"), "{u2:?}");

    wait_polls(&log, 2).await;
    let requests = stream_requests(&log);
    assert!(requests.len() >= 2, "{requests:?}");
    assert!(requests[1]["params"]["cursor"].is_null(), "第 2 次 cursor");

    // 沒有 Gap：直接是 e2。
    let u3 = tokio::time::timeout(Duration::from_secs(15), rx.recv()).await.expect("e2").expect("事件 e2");
    assert!(matches!(&u3, EventUpdate::Event(e) if e["eventId"] == "e2"), "{u3:?}");
}

/// `crash`：`Active` 後是 `Stopped`，文字含 `disconnected`。
#[tokio::test]
async fn push_crash() {
    let dir = tempfile::tempdir().unwrap();
    let log = dir.path().join("log");
    let client = Arc::new(stdio("crash", &log).await);
    let event = json!({"name": "build.finished", "delivery": ["push", "poll"]});
    let mut rx = client.subscribe_event(&event, json!({}));

    let u1 = tokio::time::timeout(Duration::from_secs(15), rx.recv()).await.expect("Active").expect("Active");
    assert!(matches!(u1, EventUpdate::Active), "{u1:?}");

    let u2 = tokio::time::timeout(Duration::from_secs(10), rx.recv()).await.expect("Stopped").expect("Stopped");
    match &u2 {
        EventUpdate::Stopped(msg) => assert!(msg.contains("disconnected"), "{msg}"),
        other => panic!("期待 Stopped，得到 {other:?}"),
    }
}

/// `echo`：同一個連線同時訂閱兩個事件名稱 → 各自只收到自己的事件，
/// 兩個 `eventId` 相同也都會收到。
#[tokio::test]
async fn push_echo() {
    let dir = tempfile::tempdir().unwrap();
    let log = dir.path().join("log");
    let client = Arc::new(stdio("echo", &log).await);

    let mut rx1 = client.subscribe_event(&json!({"name": "echo.a", "delivery": ["push", "poll"]}), json!({}));
    let mut rx2 = client.subscribe_event(&json!({"name": "echo.b", "delivery": ["push", "poll"]}), json!({}));

    let a1 = tokio::time::timeout(Duration::from_secs(15), rx1.recv()).await.expect("Active").expect("Active");
    let a2 = tokio::time::timeout(Duration::from_secs(15), rx2.recv()).await.expect("Active").expect("Active");
    assert!(matches!(a1, EventUpdate::Active), "{a1:?}");
    assert!(matches!(a2, EventUpdate::Active), "{a2:?}");

    let e1 = tokio::time::timeout(Duration::from_secs(15), rx1.recv()).await.expect("事件 a").expect("事件 a");
    let e2 = tokio::time::timeout(Duration::from_secs(15), rx2.recv()).await.expect("事件 b").expect("事件 b");
    match (&e1, &e2) {
        (EventUpdate::Event(v1), EventUpdate::Event(v2)) => {
            assert_eq!(v1["eventId"], "same-id", "{v1:?}");
            assert_eq!(v2["eventId"], "same-id", "{v2:?}");
            assert_eq!(v1["name"], "echo.a", "{v1:?}");
            assert_eq!(v2["name"], "echo.b", "{v2:?}");
        }
        other => panic!("期待兩個 Event，得到 {other:?}"),
    }
}

/// `silent`：訂閱後 `call_tool` 仍成功；等 3 秒 `rx` 沒有內容也沒有結束。
#[tokio::test]
async fn push_silent() {
    let dir = tempfile::tempdir().unwrap();
    let log = dir.path().join("log");
    let client = Arc::new(stdio("silent", &log).await);
    let event = json!({"name": "silent", "delivery": ["push", "poll"]});
    let mut rx = client.subscribe_event(&event, json!({}));

    let result = client.call_tool("echo", json!({})).await;
    assert!(result.is_ok(), "call_tool 應成功：{result:?}");

    let r = tokio::time::timeout(Duration::from_secs(3), rx.recv()).await;
    assert!(r.is_err(), "3 秒內不應有內容，也不應結束：{r:?}");
}
