//! MCP 推送串流（REQ-319 FR-319-21）：舊版開 GET 接收 `list_changed` 等通知；新版 MCP 2026-07-28
//! 沒有 GET 端點，改以 POST `subscriptions/listen` 訂閱工具清單變動。
//! 由 `McpClient::start_background` 在連線成功後啟動。背景工作只持有連線的 `Weak`：
//! 等待網路或計時期間不可以持有 `Arc`，否則連線永遠不會釋放。

use super::headers::media_type;
use super::reconnect::LinkState;
use super::{sse, HttpConnection};
use crate::modern::with_meta;
use reqwest::header::{HeaderValue, CONTENT_TYPE};
use serde_json::{json, Value};
use std::sync::atomic::Ordering;
use std::sync::{Arc, Weak};
use std::time::Duration;
use tokio::sync::watch;

/// 重連間隔（秒）；最後一個值重複使用。單元測試可傳入較短的陣列。
const RECONNECT_SECS: [u64; 6] = [1, 2, 4, 8, 16, 30];

/// 接續位置（舊版 SSE 用）。
#[derive(Default)]
struct Position {
    session: Option<String>,
    last_id: Option<HeaderValue>,
}

/// 新版訂閱狀態。
#[derive(Default, Clone, Copy, PartialEq, Eq, Debug)]
enum SubState {
    #[default]
    /// 尚未送出 `subscriptions/listen`，或等待 link 變動重新判斷。
    Idle,
    /// 已送出 `subscriptions/listen`，等待第一則 `acknowledged`。
    Pending,
    /// 已收到第一則 `acknowledged`，訂閱成功。
    Subscribed,
}

/// `subscriptions/listen` 單次回覆的結果。
enum SubOutcome {
    /// 串流正常結束（收到 `result`），照間隔重連。
    Reconnect,
    /// 收到 `error` 或永久失敗，停止背景工作。
    Stop,
}

/// 訂閱串流中的一則事件處理結果（純函式，供單元測試）。
#[derive(Default, Debug, PartialEq, Eq)]
enum SubEvent {
    #[default]
    Ignore,
    /// 重新訂閱成功，要把 `tools_changed` 設為 true。
    SetToolsChanged,
    /// 伺服器確認不支援變動通知，停止訂閱。
    Stop,
}

/// 啟動背景工作；`shutdown()` 與 `Drop` 以存下的 `AbortHandle` 中止它。
pub(crate) fn start(conn: &Arc<HttpConnection>) {
    let task = tokio::spawn(push_loop(Arc::downgrade(conn), conn.link.subscribe(), &RECONNECT_SECS));
    if let Some(old) = conn.push_abort.lock().unwrap().replace(task.abort_handle()) {
        old.abort();
    }
}

async fn push_loop(weak: Weak<HttpConnection>, mut link: watch::Receiver<LinkState>, delays: &[u64]) {
    let mut position = Position::default();
    let mut state = SubState::default();
    let mut subscribed_once = false;
    let mut failures = 0;
    loop {
        // 斷線期間暫停，由 `reconnect.rs` 恢復連線；連線已釋放時結束。
        if link.wait_for(|s| *s == LinkState::Connected).await.is_err() {
            return;
        }
        let Some(conn) = weak.upgrade() else { return };
        let session = conn.snapshot();

        if session.modern {
            // 新版：沒有 GET 端點。依能力宣告決定是否送 subscriptions/listen。
            if !session.list_changed {
                // 沒有宣告：不送請求，等連線狀態改變（link 變動）再重新判斷，
                // 不結束工作，也不可空轉。
                if link.wait_for(|s| *s != LinkState::Connected).await.is_err() {
                    return;
                }
                continue;
            }
            match subscribe_once(&conn, &mut state, &mut subscribed_once).await {
                SubOutcome::Reconnect => {
                    let secs = delays[failures.min(delays.len() - 1)];
                    failures += 1;
                    tokio::time::sleep(Duration::from_secs(secs)).await;
                    continue;
                }
                SubOutcome::Stop => return,
            }
        } else {
            // 舊版：開 GET 接收 SSE。
            let Some(get) = request(&weak, &mut position) else { return };
            let sent = get.send().await;
            if sent.as_ref().is_err_and(|e| e.is_connect()) {
                if let Some(conn) = weak.upgrade() {
                    conn.connection_refused();
                }
            }
            if let Ok(resp) = sent {
                let status = resp.status().as_u16();
                if stops(status, position.session.is_some()) {
                    return log(&weak, &format!("push stream stopped with HTTP {status}"));
                }
                if is_event_stream(&resp) && read(&weak, resp, &mut position).await {
                    failures = 0;
                }
            }
            let secs = delays[failures.min(delays.len() - 1)];
            failures += 1;
            tokio::time::sleep(Duration::from_secs(secs)).await;
        }
    }
}

/// 以目前的 session 組 GET；連線已釋放或伺服器是新版時為 `None`。
fn request(weak: &Weak<HttpConnection>, position: &mut Position) -> Option<reqwest::RequestBuilder> {
    let conn = weak.upgrade()?;
    let session = conn.snapshot();
    // 新版沒有 GET 串流（由 subscribe_once 處理）。
    if session.modern {
        return None;
    }
    if session.id != position.session {
        *position = Position { session: session.id.clone(), last_id: None };
    }
    let get = conn.with_headers(conn.client.get(conn.url.as_str()), "text/event-stream", &session);
    Some(match &position.last_id {
        Some(id) => get.header("Last-Event-ID", id.clone()),
        None => get,
    })
}

/// 伺服器不提供推送串流：405 與其他 4xx。408、429 與帶 session 的 404 會再試。
fn stops(status: u16, has_session: bool) -> bool {
    (400..500).contains(&status) && !matches!(status, 408 | 429) && !(status == 404 && has_session)
}

fn is_event_stream(resp: &reqwest::Response) -> bool {
    let content_type = resp.headers().get(CONTENT_TYPE).and_then(|v| v.to_str().ok()).unwrap_or_default();
    resp.status().is_success() && media_type(content_type) == "text/event-stream"
}

/// 讀到舊版串流結束；回傳是否收到內容。不套用閒置上限：沒有通知時可以長時間沒有資料。
async fn read(weak: &Weak<HttpConnection>, mut resp: reqwest::Response, position: &mut Position) -> bool {
    let mut parser = sse::Parser::default();
    let mut received = false;
    while let Ok(Some(chunk)) = resp.chunk().await {
        let Some(conn) = weak.upgrade() else { return received };
        let events = match parser.feed(&chunk) {
            Ok(events) => events,
            Err(e) => {
                log(weak, &format!("push stream closed: {e}"));
                return false; // 超過上限：照失敗的間隔重連，避免每秒重收一次
            }
        };
        received = true;
        let session = conn.snapshot();
        for event in events {
            if let Some(id) = &event.id {
                // 事件 id 由伺服器決定，可能含不能放進標頭的字元。
                position.last_id = HeaderValue::from_bytes(id.as_bytes()).ok();
            }
            let Ok(value) = serde_json::from_str::<Value>(&event.data) else { continue };
            for frame in super::response::frames(value) {
                conn.handle_frame(&frame, None, &session);
            }
        }
    }
    received
}

/// 送出一次 `subscriptions/listen`（新版），讀取串流中的通知與自己的回覆。
async fn subscribe_once(
    conn: &HttpConnection,
    state: &mut SubState,
    subscribed_once: &mut bool,
) -> SubOutcome {
    let id = conn.next_id.fetch_add(1, Ordering::SeqCst);
    let params = json!({"notifications": {"toolsListChanged": true}});
    let body = json!({"jsonrpc": "2.0", "id": id, "method": "subscriptions/listen", "params": with_meta(params)});
    let session = conn.snapshot();
    let mut resp = match conn.post(&body, &session).send().await {
        Ok(r) => r,
        Err(_) => return SubOutcome::Reconnect,
    };
    let status = resp.status().as_u16();
    if !(200..=299).contains(&status) {
        // 4xx：不再訂閱，工具照常可用。
        return SubOutcome::Stop;
    }
    // 讀 SSE 串流中的通知與自己的回覆。
    let mut parser = sse::Parser::default();
    while let Ok(Some(chunk)) = resp.chunk().await {
        let events = match parser.feed(&chunk) {
            Ok(ev) => ev,
            Err(_) => return SubOutcome::Reconnect,
        };
        for event in events {
            let Ok(frame) = serde_json::from_str::<Value>(&event.data) else { continue };
            // 自己的回覆：有 id 且與本次相同。
            if frame.get("id").and_then(Value::as_u64) == Some(id) {
                if frame.get("result").is_some() {
                    return SubOutcome::Reconnect; // 伺服器正常結束，照間隔重連
                }
                if frame.get("error").is_some() {
                    return SubOutcome::Stop; // 錯誤，停止
                }
                continue;
            }
            // 伺服器主動推送的通知。
            match process_subscription_event(&frame, state, subscribed_once) {
                SubEvent::SetToolsChanged => {
                    conn.notifications.tools_changed.store(true, Ordering::SeqCst);
                }
                SubEvent::Stop => return SubOutcome::Stop,
                SubEvent::Ignore => {}
            }
        }
    }
    // 串流結束而未收到回覆：照間隔重連。
    SubOutcome::Reconnect
}

/// 處理一則訂閱串流事件（純函式，供單元測試）。不處理自己的 JSON-RPC 回覆（有 id）。
fn process_subscription_event(
    frame: &Value,
    state: &mut SubState,
    subscribed_once: &mut bool,
) -> SubEvent {
    let Some(method) = frame.get("method").and_then(Value::as_str) else {
        return SubEvent::Ignore;
    };
    match method {
        "notifications/subscriptions/acknowledged" => {
            if !*subscribed_once {
                *subscribed_once = true;
                *state = SubState::Subscribed;
                // 第一次訂閱成功不必重新列出工具。
                SubEvent::Ignore
            } else {
                // 重新訂閱成功：重新列出工具。
                *state = SubState::Subscribed;
                SubEvent::SetToolsChanged
            }
        }
        "notifications/tools/list_changed" => {
            let on = frame
                .get("params")
                .and_then(|p| p.get("toolsListChanged"))
                .and_then(Value::as_bool)
                == Some(true);
            if on {
                SubEvent::SetToolsChanged
            } else {
                // 已確認不為 true，停止訂閱，工具照常可用。
                SubEvent::Stop
            }
        }
        _ => SubEvent::Ignore,
    }
}

fn log(weak: &Weak<HttpConnection>, message: &str) {
    if let Some(conn) = weak.upgrade() {
        oh_my_moda_config::debug::log("mcp", format!("MCP server '{}': {message}", conn.server));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn subscribe_event_acknowledged_first_time() {
        let mut state = SubState::default();
        let mut once = false;
        let frame = json!({"jsonrpc": "2.0", "method": "notifications/subscriptions/acknowledged", "params": {}});
        assert_eq!(process_subscription_event(&frame, &mut state, &mut once), SubEvent::Ignore);
        assert!(once);
        assert_eq!(state, SubState::Subscribed);
    }

    #[test]
    fn subscribe_event_acknowledged_second_time_sets_tools_changed() {
        let mut state = SubState::Subscribed;
        let mut once = true;
        let frame = json!({"jsonrpc": "2.0", "method": "notifications/subscriptions/acknowledged", "params": {}});
        assert_eq!(process_subscription_event(&frame, &mut state, &mut once), SubEvent::SetToolsChanged);
        assert_eq!(state, SubState::Subscribed);
    }

    #[test]
    fn subscribe_event_list_changed_true_sets_tools_changed() {
        let mut state = SubState::default();
        let mut once = false;
        let frame = json!({"jsonrpc": "2.0", "method": "notifications/tools/list_changed", "params": {"toolsListChanged": true}});
        assert_eq!(process_subscription_event(&frame, &mut state, &mut once), SubEvent::SetToolsChanged);
    }

    #[test]
    fn subscribe_event_list_changed_false_stops() {
        let mut state = SubState::default();
        let mut once = false;
        let frame = json!({"jsonrpc": "2.0", "method": "notifications/tools/list_changed", "params": {"toolsListChanged": false}});
        assert_eq!(process_subscription_event(&frame, &mut state, &mut once), SubEvent::Stop);
    }

    #[test]
    fn subscribe_event_unknown_method_ignored() {
        let mut state = SubState::default();
        let mut once = false;
        let frame = json!({"jsonrpc": "2.0", "method": "notifications/message", "params": {}});
        assert_eq!(process_subscription_event(&frame, &mut state, &mut once), SubEvent::Ignore);
    }

    #[test]
    fn subscribe_event_own_response_ignored() {
        let mut state = SubState::default();
        let mut once = false;
        let frame = json!({"jsonrpc": "2.0", "id": 7, "result": {}});
        assert_eq!(process_subscription_event(&frame, &mut state, &mut once), SubEvent::Ignore);
    }
}
