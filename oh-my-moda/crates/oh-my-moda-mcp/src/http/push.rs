//! MCP 推送串流（REQ-319 FR-319-21）：初始化後開一條 GET，接收 `list_changed` 等通知。
//! 由 `McpClient::start_background` 在連線成功後啟動。背景工作只持有連線的 `Weak`：
//! 等待網路或計時期間不可以持有 `Arc`，否則連線永遠不會釋放。

use super::{sse, HttpConnection, Reconnect};
use super::headers::media_type;
use reqwest::header::{HeaderValue, CONTENT_TYPE};
use serde_json::Value;
use std::sync::{Arc, Weak};
use std::time::Duration;

/// 重連間隔（秒）；最後一個值重複使用。
const RECONNECT_SECS: [u64; 6] = [1, 2, 4, 8, 16, 30];

/// 接續位置：最近一次的事件 id，只在同一個 session 內有效。
#[derive(Default)]
struct Position {
    session: Option<String>,
    last_id: Option<HeaderValue>,
}

/// 啟動背景工作；`shutdown()` 與 `Drop` 以存下的 `AbortHandle` 中止它。
pub(crate) fn start(conn: &Arc<HttpConnection>, state: Arc<Reconnect>) {
    let weak = Arc::downgrade(conn);
    let task = tokio::spawn(push_loop(weak, state));
    if let Some(old) = conn.push_abort.lock().unwrap().replace(task.abort_handle()) {
        old.abort();
    }
}

async fn push_loop(weak: Weak<HttpConnection>, state: Arc<Reconnect>) {
    let mut position = Position::default();
    let mut failures = 0;
    loop {
        // 推送串流在狀態不是 Connected 時暫停，恢復後再繼續。
        state.wait_connected().await;
        // `request` 只在組請求時短暫持有 `Arc`；連線已釋放則結束。
        let Some(get) = request(&weak, &mut position) else { return };
        if let Ok(resp) = get.send().await {
            let status = resp.status().as_u16();
            if stops(status, position.session.is_some()) {
                return log(&weak, &format!("push stream stopped with HTTP {status}"));
            }
            if is_event_stream(&resp) && read(&weak, resp, &mut position).await {
                failures = 0;
            }
        }
        let secs = RECONNECT_SECS[failures.min(RECONNECT_SECS.len() - 1)];
        failures += 1;
        tokio::time::sleep(Duration::from_secs(secs)).await;
    }
}

/// 以目前的 session 組 GET；連線已釋放時為 `None`。
fn request(weak: &Weak<HttpConnection>, position: &mut Position) -> Option<reqwest::RequestBuilder> {
    let conn = weak.upgrade()?;
    let session = conn.snapshot();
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

/// 讀到串流結束；回傳是否收到內容。不套用閒置上限：沒有通知時可以長時間沒有資料。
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

fn log(weak: &Weak<HttpConnection>, message: &str) {
    if let Some(conn) = weak.upgrade() {
        oh_my_moda_config::debug::log("mcp", format!("MCP server '{}': {message}", conn.server));
    }
}

#[cfg(test)]
mod tests;
