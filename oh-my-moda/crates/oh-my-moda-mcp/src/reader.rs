//! Background task that owns an MCP server's stdout and dispatches every
//! JSON-RPC frame: responses to their waiting request, server requests to a
//! minimal reply, notifications to the `list_changed` flag (REQ-287) and the
//! optional event sink (SA-267).

use crate::connection::{write_line, SharedStdin};
use crate::events::{McpEvent, McpEventSink};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use tokio::io::{AsyncBufReadExt, BufReader};
use tokio::process::ChildStdout;
use tokio::sync::{mpsc, oneshot};

/// A JSON-RPC response: `Ok(result)` or `Err(error object)`.
pub(crate) type Reply = Result<Value, Value>;

/// 訂閱串流的訊息框架：伺服器主動送來的通知，或串流結束的回應。
#[derive(Debug)]
pub(crate) enum StreamFrame {
    Notification(String, Value),
    End(Reply),
}

/// Requests waiting for a response, keyed by JSON-RPC `id`. Once `eof` is
/// set no waiter is registered any more (the request fails immediately).
/// `streams` keys the JSON-RPC `id` of an opened `events/stream` subscription
/// to the channel that delivers its notifications and its final `End`.
#[derive(Default)]
pub(crate) struct Pending {
    pub(crate) waiters: HashMap<u64, oneshot::Sender<Reply>>,
    pub(crate) streams: HashMap<u64, mpsc::Sender<StreamFrame>>,
    pub(crate) eof: bool,
    /// 最後一次收到伺服器任何 JSON-RPC 訊息的時間（閒置上限用）。
    pub(crate) last_received: Option<tokio::time::Instant>,
}

/// Where the server's notifications go.
pub(crate) struct Notifications {
    pub(crate) server: String,
    pub(crate) sink: Option<McpEventSink>,
    pub(crate) tools_changed: Arc<AtomicBool>,
}

pub(crate) async fn run(
    stdout: ChildStdout,
    stdin: SharedStdin,
    pending: Arc<std::sync::Mutex<Pending>>,
    notifications: Notifications,
) {
    let mut lines = BufReader::new(stdout).lines();
    while let Ok(Some(line)) = lines.next_line().await {
        let Ok(frame) = serde_json::from_str::<Value>(line.trim()) else {
            continue; // non-JSON noise on stdout is ignored
        };
        if let Some(reply) = handle_frame(&frame, &pending, &notifications) {
            let _ = write_line(&stdin, &reply).await;
        }
    }
    // EOF or read error: fail every waiting request and close every stream.
    let mut pending = pending.lock().unwrap();
    pending.eof = true;
    pending.waiters.clear();
    pending.streams.clear();
}

/// 把 `notifications/events/*` 交給 `_meta` 指定的訂閱；找不到就略過。
/// 不等待接收端，否則同一連線的工具呼叫會卡住；頻道滿了就移除登記，由接收端重新訂閱。
fn deliver_event(pending: &std::sync::Mutex<Pending>, method: &Value, frame: &Value) {
    let params = frame.get("params").cloned().unwrap_or(Value::Null);
    let id = &params["_meta"]["io.modelcontextprotocol/subscriptionId"];
    let Some(id) = id.as_u64().or_else(|| id.as_str().and_then(|s| s.parse().ok())) else {
        return;
    };
    let method = method.as_str().unwrap_or_default().to_string();
    let mut pending = pending.lock().unwrap();
    let Some(tx) = pending.streams.get(&id) else { return };
    if tx.try_send(StreamFrame::Notification(method, params)).is_err() {
        pending.streams.remove(&id);
    }
}

/// 處理一個 JSON-RPC frame（stdio 與 WebSocket 共用）；回傳要寫回連線的回覆，由呼叫者送出。
/// 伺服器請求回最小回覆；`notifications/events/*` 交給對應的訂閱，其他通知交給 `notifications`；回應交給等待者。
pub(crate) fn handle_frame(frame: &Value, pending: &std::sync::Mutex<Pending>, notifications: &Notifications) -> Option<Value> {
    pending.lock().unwrap().last_received = Some(tokio::time::Instant::now());
    if let Some(method) = frame.get("method") {
        if let Some(req_id) = frame.get("id") {
            return Some(server_request_reply(req_id, method));
        }
        if method.as_str().is_some_and(|m| m.starts_with("notifications/events/")) {
            deliver_event(pending, method, frame);
        } else {
            notifications.deliver(method, frame);
        }
        return None;
    }
    let id = frame.get("id").and_then(Value::as_u64)?;
    let reply = match frame.get("error") {
        Some(err) => Err(err.clone()),
        None => Ok(frame.get("result").cloned().unwrap_or(Value::Null)),
    };
    let mut pending = pending.lock().unwrap();
    if let Some(tx) = pending.streams.remove(&id) {
        let _ = tx.try_send(StreamFrame::End(reply)); // 滿了就丟掉：接收端讀完會得到 `None`
    } else if let Some(tx) = pending.waiters.remove(&id) {
        // No waiter: stale response to an earlier, timed-out request.
        let _ = tx.send(reply);
    }
    None
}

impl Notifications {
    pub(crate) fn deliver(&self, method: &Value, frame: &Value) {
        let Some(method) = method.as_str() else {
            return;
        };
        if method == "notifications/tools/list_changed" {
            self.tools_changed.store(true, Ordering::SeqCst);
            return;
        }
        let Some(sink) = &self.sink else {
            return;
        };
        let params = frame.get("params").cloned().unwrap_or(Value::Null);
        if let Some(event) = McpEvent::from_notification(&self.server, method, &params) {
            sink(event);
        }
    }
}

fn server_request_reply(id: &Value, method: &Value) -> Value {
    if method.as_str() == Some("ping") {
        json!({"jsonrpc": "2.0", "id": id, "result": {}})
    } else {
        json!({"jsonrpc": "2.0", "id": id, "error": {"code": -32601, "message": "Method not found"}})
    }
}
