//! MCP 推送串流（REQ-319 FR-319-21）：初始化後開一條 GET，接收 `list_changed` 等通知。
//! 新版伺服器（MCP 2026-07-28）沒有 GET 串流，改以 [`listen`] 訂閱工具清單變動。
//! 由 `McpClient::start_background` 在連線成功後啟動。背景工作只持有連線的 `Weak`：
//! 等待網路或計時期間不可以持有 `Arc`，否則連線永遠不會釋放。

mod listen;

use super::headers::media_type;
use super::reconnect::LinkState;
use super::{sse, HttpConnection};
use reqwest::header::{HeaderValue, CONTENT_TYPE};
use serde_json::Value;
use std::sync::{Arc, Weak};
use std::time::Duration;
use tokio::sync::watch;

/// 重連間隔（秒）；最後一個值重複使用。
const RECONNECT_SECS: [u64; 6] = [1, 2, 4, 8, 16, 30];

/// 接續位置：最近一次的事件 id，只在同一個 session 內有效。
#[derive(Default)]
struct Position {
    session: Option<String>,
    last_id: Option<HeaderValue>,
}

/// 啟動背景工作；`shutdown()` 與 `Drop` 以存下的 `AbortHandle` 中止它。
pub(crate) fn start(conn: &Arc<HttpConnection>) {
    let task = tokio::spawn(push_loop(Arc::downgrade(conn), conn.link.subscribe()));
    if let Some(old) = conn.push_abort.lock().unwrap().replace(task.abort_handle()) {
        old.abort();
    }
}

/// 這一輪要開的串流。
enum Open {
    Get(reqwest::RequestBuilder),
    /// 新版伺服器的訂閱，以及它的 JSON-RPC id。
    Listen(reqwest::RequestBuilder, u64),
    /// 新版伺服器沒有宣告會通知清單變動。
    Nothing,
}

async fn push_loop(weak: Weak<HttpConnection>, mut link: watch::Receiver<LinkState>) {
    let mut position = Position::default();
    let mut subscription = listen::Subscription::default();
    let mut failures = 0;
    loop {
        // 斷線期間暫停，由 `reconnect.rs` 恢復連線；連線已釋放時結束。
        if link.wait_for(|state| *state == LinkState::Connected).await.is_err() {
            return;
        }
        // `open` 只在組請求時短暫持有 `Arc`。
        let (request, listen_id) = match open(&weak, &mut position) {
            None => return,
            Some(Open::Get(get)) => (get, None),
            Some(Open::Listen(post, id)) => (post, Some(id)),
            // 重新連線後可能換成另一個版本的伺服器，屆時再判斷。
            Some(Open::Nothing) => {
                if link.changed().await.is_err() {
                    return;
                }
                continue;
            }
        };
        let sent = request.send().await;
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
            if let Some(id) = listen_id {
                match subscription.read(&weak, resp, id).await {
                    listen::End::Stop(reason) => return log(&weak, &format!("tool change subscription stopped: {reason}")),
                    listen::End::Retry { stable: true } => failures = 0,
                    listen::End::Retry { stable: false } => {}
                }
            } else if is_event_stream(&resp) && read(&weak, resp, &mut position).await {
                failures = 0;
            }
        }
        let secs = RECONNECT_SECS[failures.min(RECONNECT_SECS.len() - 1)];
        failures += 1;
        tokio::time::sleep(Duration::from_secs(secs)).await;
    }
}

/// 依目前的 session 決定要開的串流；連線已釋放時為 `None`。
fn open(weak: &Weak<HttpConnection>, position: &mut Position) -> Option<Open> {
    let conn = weak.upgrade()?;
    let session = conn.snapshot();
    if session.modern {
        *position = Position::default();
        if !session.list_changed {
            return Some(Open::Nothing);
        }
        let (post, id) = listen::request(&conn, &session);
        return Some(Open::Listen(post, id));
    }
    if session.id != position.session {
        *position = Position { session: session.id.clone(), last_id: None };
    }
    let get = conn.with_headers(conn.client.get(conn.url.as_str()), "text/event-stream", &session);
    Some(Open::Get(match &position.last_id {
        Some(id) => get.header("Last-Event-ID", id.clone()),
        None => get,
    }))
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
