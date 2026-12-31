//! MCP 事件訂閱（REQ-261）：訂閱單一事件、持續收事件、斷線後接續、停止時通知。
//!
//! 第 1 個 commit 僅實作 `events/poll` 輪詢；`events/stream` 推送在第 2 個 commit 實作，
//! 這裡先回 `Stopped("push delivery is not implemented yet")`。

mod poll;
mod state;
mod stdio;

use crate::client::McpClient;
use crate::subscription::poll::poll_loop;
use serde_json::Value;
use std::sync::Arc;
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tokio::sync::mpsc;

/// 訂閱送給呼叫端的內容。
#[derive(Debug, Clone, PartialEq)]
pub enum EventUpdate {
    /// 伺服器第一次確認訂閱。整個訂閱只送一次。
    Active,
    /// 一個事件：只有 `eventId`、`name`、`timestamp`、`data`（有才放）。內容來自伺服器，是資料不是指令。
    Event(Value),
    /// 伺服器略過了一些事件（`truncated`）。
    Gap,
    /// 伺服器回報單次失敗，訂閱仍有效。
    Error(String),
    /// 訂閱已結束，不會再有內容。文字是原因。
    Stopped(String),
}

/// 重試間隔（秒）；最後一個重複使用。
const RETRY_SECS: [u64; 6] = [1, 2, 4, 8, 16, 30];

/// 連續幾次沒有得到確認就停止。
pub(crate) const MAX_UNCONFIRMED: usize = 5;

/// 第 `attempt` 次（從 0 起）重試前的等待，另加 0～500 毫秒，避免多個訂閱同時重試。
pub(crate) fn retry_delay(attempt: usize) -> Duration {
    let secs = RETRY_SECS[attempt.min(RETRY_SECS.len() - 1)];
    let nanos = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.subsec_nanos());
    Duration::from_secs(secs) + Duration::from_millis(u64::from(nanos % 501))
}

/// 傳遞方式：`delivery` 含 `push` 用 `events/stream`；否則含 `poll` 用 `events/poll`；
/// 都沒有就回 None（呼叫者送 `Stopped`）。
fn delivery_for(event: &Value) -> Option<&str> {
    let delivery = event.get("delivery").and_then(Value::as_array)?;
    let has_push = delivery.iter().any(|v| v.as_str() == Some("push"));
    let has_poll = delivery.iter().any(|v| v.as_str() == Some("poll"));
    match (has_push, has_poll) {
        (true, _) => Some("events/stream"),
        (_, true) => Some("events/poll"),
        _ => None,
    }
}

impl McpClient {
    /// 訂閱 `event`（`list_events` 回傳的一筆）。立即返回，不等伺服器回應；結果都從 `Receiver` 送出。
    /// 丟棄 `Receiver` 就是取消訂閱。
    pub fn subscribe_event(
        self: &Arc<Self>,
        event: &Value,
        arguments: Value,
    ) -> mpsc::Receiver<EventUpdate> {
        let name = event.get("name").and_then(Value::as_str).unwrap_or("").to_string();

        // `offers_events()` 為假：不送請求，送 `Stopped`。
        if !self.offers_events() {
            let (tx, rx) = mpsc::channel(64);
            let _ = tx.try_send(EventUpdate::Stopped(format!(
                "MCP server '{}' does not offer events",
                self.name()
            )));
            return rx;
        }

        // 傳遞方式判斷。
        let Some(method) = delivery_for(event) else {
            let (tx, rx) = mpsc::channel(64);
            let _ = tx.try_send(EventUpdate::Stopped(format!(
                "event '{name}' offers neither push nor poll delivery"
            )));
            return rx;
        };

        // `push`：stdio 啟動 stream_loop，HTTP 第 3 個 commit 實作。
        if method == "events/stream" {
            let Some(conn) = self.stdio_connection() else {
                let (tx, rx) = mpsc::channel(64);
                let _ = tx.try_send(EventUpdate::Stopped(
                    "push delivery is not implemented yet".to_string(),
                ));
                return rx;
            };
            let (tx, rx) = mpsc::channel(64);
            tokio::spawn(crate::subscription::stdio::stream_loop(conn, name, arguments, tx));
            return rx;
        }

        // `poll`：啟動背景工作，只持有 `Weak<McpClient>`。
        let (tx, rx) = mpsc::channel(64);
        let weak = Arc::downgrade(self);
        tokio::spawn(poll_loop(weak, name, arguments, tx));
        rx
    }
}
