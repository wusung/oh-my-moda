//! 訂閱狀態機：無 I/O，純函式處理伺服器送來的訊息與頁面結果。

use crate::subscription::EventUpdate;
use serde_json::Value;
use std::collections::VecDeque;
use std::time::Duration;

/// 訂閱的狀態：事件名稱、參數、目前位置、已見過的事件 id（去重）、是否已確認、心跳間隔。
pub(crate) struct State {
    name: String,
    arguments: Value,
    cursor: Option<String>,
    seen: VecDeque<String>,
    confirmed: bool,
    heartbeat: Duration,
}

/// 伺服器訊息處理後的動作。
#[derive(Debug)]
pub(crate) enum Signal {
    Nothing,
    Update(EventUpdate),
    Error(Value),
    Terminated(Value),
}

/// 一頁輪詢結果。
pub(crate) struct Page {
    pub(crate) updates: Vec<EventUpdate>,
    pub(crate) wait: Duration,
}

/// `seen` 佇列上限。
const MAX_SEEN: usize = 256;

impl State {
    /// 建立新的訂閱狀態。
    pub(crate) fn new(name: String, arguments: Value) -> Self {
        Self {
            name,
            arguments,
            cursor: None,
            seen: VecDeque::new(),
            confirmed: false,
            heartbeat: Duration::from_secs(30),
        }
    }

    /// 伺服器確認的心跳間隔。
    pub(crate) fn heartbeat(&self) -> Duration {
        self.heartbeat
    }

    /// 請求參數：`{"name", "arguments", "cursor"}`。沒有位置時 `cursor` 是 `null`。
    pub(crate) fn params(&self) -> Value {
        serde_json::json!({
            "name": self.name,
            "arguments": self.arguments,
            "cursor": self.cursor,
        })
    }

    /// 處理一則 `notifications/events/<kind>` 通知。
    pub(crate) fn notification(&mut self, kind: &str, params: &Value) -> Signal {
        match kind {
            "active" => self.handle_active(params),
            "event" => {
                self.update_cursor(params);
                self.event(params)
            }
            "heartbeat" => {
                self.update_cursor(params);
                Signal::Nothing
            }
            "error" => Signal::Error(params.get("error").cloned().unwrap_or(Value::Null)),
            "terminated" => Signal::Terminated(params.get("error").cloned().unwrap_or(Value::Null)),
            _ => Signal::Nothing,
        }
    }

    /// 處理一個事件發生：只保留 `eventId`、`name`、`timestamp`、`data`（有才放）。
    fn event(&mut self, occurrence: &Value) -> Signal {
        let event_id = occurrence.get("eventId").and_then(Value::as_str);
        if let Some(id) = event_id {
            if self.seen.contains(&id.to_string()) {
                return Signal::Nothing;
            }
            self.seen.push_back(id.to_string());
            if self.seen.len() > MAX_SEEN {
                self.seen.pop_front();
            }
        }
        let mut filtered = serde_json::Map::new();
        for key in ["eventId", "name", "timestamp", "data"] {
            if let Some(v) = occurrence.get(key) {
                filtered.insert(key.to_string(), v.clone());
            }
        }
        Signal::Update(EventUpdate::Event(Value::Object(filtered)))
    }

    /// 處理 `active` 確認：更新位置與 `heartbeat`，然後判斷送 `Gap`、`Active` 或 `Nothing`。
    ///
    /// 順序：第一次確認一律回 `Active`（同時設 `confirmed`）；已確認過且
    /// `truncated` 為真、新位置不是 null → `Gap`；其他 → `Nothing`。
    fn handle_active(&mut self, params: &Value) -> Signal {
        self.update_cursor(params);
        // 毫秒；沒有或 0 用 30 秒，限制在 1 秒～10 分鐘。
        let ms = params.get("heartbeatMs").and_then(Value::as_u64).filter(|ms| *ms > 0).unwrap_or(30_000);
        self.heartbeat = Duration::from_millis(ms.clamp(1_000, 600_000));
        // 第一次確認一律回 Active。
        if !self.confirmed {
            self.confirmed = true;
            return Signal::Update(EventUpdate::Active);
        }
        // 已確認過：truncated 為真且新位置不是 null → Gap。
        let truncated = params.get("truncated").and_then(Value::as_bool).unwrap_or(false);
        if truncated && self.cursor.is_some() {
            return Signal::Update(EventUpdate::Gap);
        }
        Signal::Nothing
    }

    /// 更新位置：以 `cursor` 欄位取代；沒有該欄位等於 `null`，`null` 時清掉位置。
    fn update_cursor(&mut self, params: &Value) {
        let new_cursor = params.get("cursor").and_then(Value::as_str).map(|s| s.to_string());
        self.cursor = new_cursor;
    }

    /// 處理一頁輪詢結果。
    pub(crate) fn page(&mut self, result: &Value) -> Page {
        let mut updates = Vec::new();

        // 第一次成功先送 Active
        if !self.confirmed {
            self.confirmed = true;
            updates.push(EventUpdate::Active);
        }

        // 記下位置更新前的舊值，判斷位置是否改變
        let old_cursor = self.cursor.clone();
        self.update_cursor(result);
        let cursor_changed = self.cursor != old_cursor;

        // `truncated` 且新位置不是 null → Gap
        let truncated = result.get("truncated").and_then(Value::as_bool).unwrap_or(false);
        if truncated && self.cursor.is_some() {
            updates.push(EventUpdate::Gap);
        }

        // 逐個事件
        if let Some(events) = result.get("events").and_then(Value::as_array) {
            for occurrence in events {
                if let Signal::Update(update) = self.event(occurrence) {
                    updates.push(update);
                }
            }
        }

        // 等待時間：hasMore 為真且這一頁有事件或位置有改變 → 零；
        // 其他用 nextPollMs（沒有就 30 秒），限制在 1 秒～1 小時。
        let has_more = result.get("hasMore").and_then(Value::as_bool).unwrap_or(false);
        let has_events = result
            .get("events")
            .and_then(Value::as_array)
            .map(|arr| !arr.is_empty())
            .unwrap_or(false);
        let wait = if has_more && (has_events || cursor_changed) {
            Duration::ZERO
        } else {
            let next_poll_ms = result.get("nextPollMs").and_then(Value::as_u64).unwrap_or(30_000);
            let wait_ms = next_poll_ms.max(1_000).min(3_600_000);
            Duration::from_millis(wait_ms)
        };

        Page { updates, wait }
    }
}

#[cfg(test)]
mod tests;
