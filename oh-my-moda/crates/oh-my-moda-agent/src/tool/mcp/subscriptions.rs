//! MCP 事件訂閱登記表（REQ-261 FR-261-04～06，D-098 第 1 個 commit）。
//!
//! `Subscriptions` 管理所有訂閱的生命週期：登記、背景工作把 `EventUpdate` 放入登記表、
//! 產生主對話通知、停止後移除。程式級靜態 `SUBSCRIPTIONS` 供 `McpEvents` 工具與迴圈使用；
//! 單元測試自建 `Subscriptions::new()`，不碰靜態。

use oh_my_moda_mcp::{EventUpdate, McpClient};
use serde_json::{json, Value};
use std::collections::{HashMap, VecDeque};
use std::sync::{Arc, LazyLock, Mutex};
use std::time::Duration;
use tokio::task::AbortHandle;

/// 程式級訂閱表（單一實例）。測試請自建 `Subscriptions::new()`，不要碰這個。
pub static SUBSCRIPTIONS: LazyLock<Subscriptions> = LazyLock::new(Subscriptions::new);

/// 待渲染的一筆通知內容。
#[derive(Clone, Debug)]
enum PendingItem {
    Event(Value),
    Gap,
    Error(String),
}

/// 一筆訂閱的狀態。
pub struct Subscription {
    /// `evt_` 開頭的 id。
    pub id: String,
    /// 伺服器名稱。
    pub server: String,
    /// 事件類型名稱。
    pub event: String,
    /// 給使用者看的說明。
    pub description: String,
    /// 背景工作的中斷控制柄。
    pub abort: AbortHandle,
    /// 待送的通知內容。
    pending: Mutex<VecDeque<PendingItem>>,
    /// 超過上限（50 筆）丟掉的事件數。
    dropped: Mutex<u64>,
    /// 訂閱已停止的原因；`None` 表示仍有效。
    stopped: Mutex<Option<String>>,
    /// `Error` 通知是否已發出（等下一個 `Active`/`Event` 清除）。
    error_signaled: Mutex<bool>,
    /// 已將 `stopped` 寫入過通知。
    stopped_notified: Mutex<bool>,
}

/// 訂閱表：以 id 索引的一筆一筆訂閱。
pub struct Subscriptions {
    items: Mutex<HashMap<String, Arc<Subscription>>>,
}

impl Subscriptions {
    pub fn new() -> Self {
        Self {
            items: Mutex::new(HashMap::new()),
        }
    }

    /// 程式級實例的存取點。
    pub(crate) fn global() -> &'static Self {
        &SUBSCRIPTIONS
    }

    /// 登記一筆新訂閱；id 已存在時回傳 `false`。
    pub fn register(&self, id: &str, server: &str, event: &str, description: &str, abort: AbortHandle) -> bool {
        let mut items = self.items.lock().unwrap_or_else(|e| e.into_inner());
        if items.contains_key(id) {
            return false;
        }
        items.insert(
            id.to_string(),
            Arc::new(Subscription {
                id: id.to_string(),
                server: server.to_string(),
                event: event.to_string(),
                description: description.to_string(),
                abort,
                pending: Mutex::new(VecDeque::new()),
                dropped: Mutex::new(0),
                stopped: Mutex::new(None),
                error_signaled: Mutex::new(false),
                stopped_notified: Mutex::new(false),
            }),
        );
        true
    }

    /// 把伺服器推送的一則 `EventUpdate` 寫入對應的訂閱。
    pub fn push_event(&self, id: &str, update: EventUpdate) {
        let entry = {
            let items = self.items.lock().unwrap_or_else(|e| e.into_inner());
            items.get(id).cloned()
        };
        let Some(entry) = entry else {
            return;
        };
        match update {
            EventUpdate::Active => {
                *entry.error_signaled.lock().unwrap_or_else(|e| e.into_inner()) = false;
                oh_my_moda_config::debug::log("mcp", format!("MCP event subscription {} active", entry.id));
            }
            EventUpdate::Event(value) => {
                let mut pending = entry.pending.lock().unwrap_or_else(|e| e.into_inner());
                let event_count = pending.iter().filter(|i| matches!(i, PendingItem::Event(_))).count();
                if event_count >= 50 {
                    if let Some(pos) = pending.iter().position(|i| matches!(i, PendingItem::Event(_))) {
                        pending.remove(pos);
                    }
                    *entry.dropped.lock().unwrap_or_else(|e| e.into_inner()) += 1;
                }
                pending.push_back(PendingItem::Event(value));
                *entry.error_signaled.lock().unwrap_or_else(|e| e.into_inner()) = false;
            }
            EventUpdate::Gap => {
                entry
                    .pending
                    .lock()
                    .unwrap_or_else(|e| e.into_inner())
                    .push_back(PendingItem::Gap);
            }
            EventUpdate::Error(msg) => {
                let mut signaled = entry.error_signaled.lock().unwrap_or_else(|e| e.into_inner());
                if !*signaled {
                    entry
                        .pending
                        .lock()
                        .unwrap_or_else(|e| e.into_inner())
                        .push_back(PendingItem::Error(msg));
                    *signaled = true;
                }
            }
            EventUpdate::Stopped(reason) => {
                *entry.stopped.lock().unwrap_or_else(|e| e.into_inner()) = Some(reason);
            }
        }
    }

    /// 標記訂閱已停止（原因由呼叫者提供）。
    pub fn set_stopped(&self, id: &str, reason: &str) {
        let entry = {
            let items = self.items.lock().unwrap_or_else(|e| e.into_inner());
            items.get(id).cloned()
        };
        if let Some(entry) = entry {
            *entry.stopped.lock().unwrap_or_else(|e| e.into_inner()) = Some(reason.to_string());
        }
    }

    /// 取走主對話所有待送通知（每筆訂閱一段）。停止的訂閱在通知取走後移除。
    pub fn take_for_main(&self) -> Vec<String> {
        let mut out = Vec::new();
        let mut to_remove = Vec::new();
        {
            let mut items = self.items.lock().unwrap_or_else(|e| e.into_inner());
            for (id, entry) in items.iter_mut() {
                let pending = std::mem::take(&mut *entry.pending.lock().unwrap_or_else(|e| e.into_inner()));
                if pending.is_empty()
                    && entry.stopped.lock().unwrap_or_else(|e| e.into_inner()).is_none()
                {
                    continue;
                }
                let stopped = entry.stopped.lock().unwrap_or_else(|e| e.into_inner()).clone();
                let dropped = *entry.dropped.lock().unwrap_or_else(|e| e.into_inner());
                let status = if stopped.is_some() { "stopped" } else { "running" };
                let summary = format!(
                    "MCP event \"{}\" from server \"{}\": {}",
                    escape(&entry.event),
                    escape(&entry.server),
                    escape(&entry.description),
                );
                let mut body = format!(
                    "<task-notification>\n<task-id>{}</task-id>\n<status>{}</status>\n<summary>{}</summary>",
                    escape(&entry.id),
                    status,
                    summary
                );
                if let Some(reason) = &stopped {
                    body.push_str(&format!("\n[Subscription stopped: {}]", escape(reason)));
                    *entry.stopped_notified.lock().unwrap_or_else(|e| e.into_inner()) = true;
                }
                for item in pending {
                    match item {
                        PendingItem::Event(value) => {
                            body.push_str(&format!(
                                "\n<event>{}</event>",
                                escape(&json_to_string(&value))
                            ));
                        }
                        PendingItem::Gap => body.push_str("\n<event>{\"gap\":true}</event>"),
                        PendingItem::Error(msg) => {
                            body.push_str(&format!("\n<event>{}</event>", escape(&msg)));
                        }
                    }
                }
                if dropped > 0 {
                    body.push_str(&format!("\n{dropped} earlier events were dropped"));
                }
                body.push_str("\n</task-notification>");
                out.push(body);
                if stopped.is_some() {
                    let notified = *entry.stopped_notified.lock().unwrap_or_else(|e| e.into_inner());
                    let still_pending = !entry.pending.lock().unwrap_or_else(|e| e.into_inner()).is_empty();
                    if notified && !still_pending {
                        to_remove.push(id.clone());
                    }
                }
            }
            for id in to_remove {
                items.remove(&id);
            }
        }
        out
    }

    /// 是否有待送給主對話的通知（應喚醒閒置的主對話）。
    pub fn wakes_main(&self) -> bool {
        let items = self.items.lock().unwrap_or_else(|e| e.into_inner());
        items.values().any(|entry| {
            let pending = entry.pending.lock().unwrap_or_else(|e| e.into_inner());
            if !pending.is_empty() {
                return true;
            }
            let stopped = entry.stopped.lock().unwrap_or_else(|e| e.into_inner());
            stopped.is_some() && *entry.stopped_notified.lock().unwrap_or_else(|e| e.into_inner()) == false
        })
    }

    /// 是否有訂閱仍有效。
    pub fn running_main(&self) -> bool {
        let items = self.items.lock().unwrap_or_else(|e| e.into_inner());
        items
            .values()
            .any(|entry| entry.stopped.lock().unwrap_or_else(|e| e.into_inner()).is_none())
    }

    /// 中止所有背景工作並清空登記表（會話切換/離開時呼叫）。
    pub fn stop_all(&self) {
        let entries: Vec<Arc<Subscription>> = {
            let items = self.items.lock().unwrap_or_else(|e| e.into_inner());
            items.values().cloned().collect()
        };
        for entry in entries {
            entry.abort.abort();
        }
        self.items.lock().unwrap_or_else(|e| e.into_inner()).clear();
    }
}

/// 事件資料轉成字串；序列化失敗則空物件。
fn json_to_string(value: &Value) -> String {
    serde_json::to_string(value).unwrap_or_else(|_| json!({}).to_string())
}

/// 跳脫通知文字中的標籤字元與 `@`（避免被當成檔案引用），照 `tool/bash/tasks/notice.rs` 的 `prompt`。
pub(crate) fn escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('@', "&#64;")
}

/// 去除終端控制碼（來自模型與伺服器的文字不得攜帶）。
pub(crate) fn strip_control(s: &str) -> String {
    let mut out = String::new();
    let mut bytes = s.bytes().peekable();
    while let Some(b) = bytes.next() {
        if b == 0x1B {
            if bytes.peek().copied() == Some(b'[') {
                bytes.next();
                while let Some(&c) = bytes.peek() {
                    bytes.next();
                    if c.is_ascii_alphabetic() {
                        break;
                    }
                }
            }
            continue;
        }
        if b.is_ascii_control() && b != b'\n' && b != b'\t' && b != b'\r' {
            continue;
        }
        out.push(b as char);
    }
    out
}

/// 背景工作：列出事件、比對名稱、訂閱、收事件直到通道關閉。
pub(crate) async fn run_subscription(
    id: String,
    client: Arc<McpClient>,
    event: Value,
    arguments: Value,
    timeout_ms: Option<u64>,
) {
    if let Some(ms) = timeout_ms {
        let id2 = id.clone();
        tokio::spawn(async move {
            tokio::time::sleep(Duration::from_millis(ms)).await;
            SUBSCRIPTIONS.set_stopped(&id2, "it reached its time limit");
        });
    }
    let event_name = event.get("name").and_then(Value::as_str).unwrap_or("").to_string();
    let Ok(events) = client.list_events().await else {
        SUBSCRIPTIONS.set_stopped(&id, "failed to list events");
        return;
    };
    let found = events
        .iter()
        .find(|e| e.get("name").and_then(Value::as_str) == Some(&event_name));
    let Some(found) = found else {
        SUBSCRIPTIONS.set_stopped(&id, "the server does not offer this event");
        return;
    };
    let mut receiver = client.subscribe_event(found, arguments);
    while let Some(update) = receiver.recv().await {
        let is_stopped = matches!(&update, EventUpdate::Stopped(_));
        SUBSCRIPTIONS.push_event(&id, update);
        if is_stopped {
            break;
        }
    }
}

#[cfg(test)]
mod tests;
