//! 新版伺服器（MCP 2026-07-28）的工具清單變動訂閱：POST `subscriptions/listen`，回應是一條長時間的 SSE。
//! 每次重新訂閱都用新的 id，不帶 `Last-Event-ID`，也不套用閒置上限。

use super::{is_event_stream, HttpConnection};
use crate::http::response::frames;
use crate::http::session::Session;
use crate::http::sse;
use crate::modern::with_meta;
use serde_json::{json, Value};
use std::sync::atomic::Ordering;
use std::sync::Weak;
use std::time::{Duration, Instant};

/// 串流至少維持這麼久，重連間隔才從頭計算；避免伺服器一確認就關閉時每秒重連。
const STABLE: Duration = Duration::from_secs(30);

/// 訂閱串流結束後的處理。
#[derive(Debug, PartialEq)]
pub(super) enum End {
    /// 照間隔重新訂閱。
    Retry { stable: bool },
    /// 不再訂閱；工具照常可用。內容是 debug log 的原因，不含伺服器送來的文字。
    Stop(&'static str),
}

/// 訂閱請求與它的 JSON-RPC id。標頭與其他新版請求相同。
pub(super) fn request(conn: &HttpConnection, session: &Session) -> (reqwest::RequestBuilder, u64) {
    let id = conn.next_id.fetch_add(1, Ordering::SeqCst);
    let params = with_meta(json!({"notifications": {"toolsListChanged": true}}));
    let body = json!({"jsonrpc": "2.0", "id": id, "method": "subscriptions/listen", "params": params});
    (conn.post(&body, session), id)
}

/// 伺服器對訂閱的確認。
#[derive(Debug, PartialEq)]
enum Ack {
    /// 第一次訂閱成功；連線後會照常列出工具。
    First,
    /// 重新訂閱成功；中斷期間可能漏掉變動，要重新列出工具。
    Again,
    /// 伺服器沒有答應通知工具清單變動。
    Declined,
}

/// 跨越多次訂閱的狀態。
#[derive(Default)]
pub(super) struct Subscription {
    /// 曾經訂閱成功。
    confirmed: bool,
}

impl Subscription {
    /// 讀到訂閱結束。
    pub(super) async fn read(&mut self, weak: &Weak<HttpConnection>, mut resp: reqwest::Response, id: u64) -> End {
        if resp.status().is_success() && !is_event_stream(&resp) {
            return End::Stop("the response is not an event stream");
        }
        let started = Instant::now();
        let mut parser = sse::Parser::default();
        // 非 2xx（408、429、5xx）不解析內容。
        while resp.status().is_success() {
            let Ok(Some(chunk)) = resp.chunk().await else { break };
            // 只在處理內容時短暫持有 `Arc`。
            let Some(conn) = weak.upgrade() else { break };
            let Ok(events) = parser.feed(&chunk) else { break };
            let values = events.iter().filter_map(|event| serde_json::from_str::<Value>(&event.data).ok());
            for frame in values.flat_map(frames) {
                if let Some(end) = self.accept(&conn, &frame, id, started) {
                    return end;
                }
            }
        }
        End::Retry { stable: started.elapsed() >= STABLE }
    }

    /// 處理一則訊息；訂閱因此結束時回傳結果。
    fn accept(&mut self, conn: &HttpConnection, frame: &Value, id: u64, started: Instant) -> Option<End> {
        match self.acknowledged(frame) {
            Some(Ack::Declined) => return Some(End::Stop("the server does not report tool changes")),
            Some(Ack::Again) => conn.notifications.tools_changed.store(true, Ordering::SeqCst),
            Some(Ack::First) => {}
            None => {}
        }
        match conn.handle_frame(frame, Some(id), &conn.snapshot())? {
            Ok(_) => Some(End::Retry { stable: started.elapsed() >= STABLE }),
            Err(_) => Some(End::Stop("the server returned an error")),
        }
    }

    /// `frame` 是訂閱的確認時，回傳確認的內容。
    fn acknowledged(&mut self, frame: &Value) -> Option<Ack> {
        if frame["method"] != "notifications/subscriptions/acknowledged" {
            return None;
        }
        if frame["params"]["notifications"]["toolsListChanged"] != true {
            return Some(Ack::Declined);
        }
        Some(if std::mem::replace(&mut self.confirmed, true) { Ack::Again } else { Ack::First })
    }
}

#[cfg(test)]
mod tests;
