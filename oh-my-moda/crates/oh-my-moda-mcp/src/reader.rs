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
        if let Some(method) = frame.get("method") {
            match frame.get("id") {
                Some(req_id) => {
                    // 伺服器到客戶端的請求（有 id）：回最小回覆。
                    let reply = server_request_reply(req_id, method);
                    let _ = write_line(&stdin, &reply).await;
                }
                None => {
                    // 通知（無 id）。
                    if method.as_str().map_or(false, |m| m.starts_with("notifications/events/")) {
                        // 訂閱事件：以 params._meta 的 subscriptionId 找對應的串流。
                        let sub_id = frame.get("params").and_then(|p| p.get("_meta")).and_then(|m| {
                            m.get("io.modelcontextprotocol/subscriptionId")
                        }).and_then(|v| {
                            v.as_u64().map(|n| n as u64)
                                .or_else(|| v.as_str().and_then(|s| s.parse::<u64>().ok()))
                        });
                        let params = frame.get("params").cloned().unwrap_or(Value::Null);
                        let delivered = sub_id.map_or(false, |sub_id| {
                            let mut pending = pending.lock().unwrap();
                            pending.streams.get_mut(&sub_id)
                                .map_or(false, |tx| tx.try_send(StreamFrame::Notification(method.to_string(), params.clone())).is_ok())
                        });
                        if !delivered {
                            if let Some(sub_id) = sub_id {
                                pending.lock().unwrap().streams.remove(&sub_id);
                            }
                        }
                        continue;
                    }
                    notifications.deliver(method, &frame);
                }
            }
            continue;
        }
        // 無 method：回應（有 id）。先檢查是否為訂閱串流的回應，再檢查一般請求的等待者。
        let Some(id) = frame.get("id").and_then(Value::as_u64) else {
            continue;
        };
        {
            let mut pending = pending.lock().unwrap();
            if let Some(tx) = pending.streams.remove(&id) {
                drop(pending);
                let reply = match frame.get("error") {
                    Some(err) => Err(err.clone()),
                    None => Ok(frame.get("result").cloned().unwrap_or(Value::Null)),
                };
                let _ = tx.try_send(StreamFrame::End(reply));
                continue;
            }
        }
        // No waiter: stale response to an earlier, timed-out request.
        if let Some(tx) = pending.lock().unwrap().waiters.remove(&id) {
            let reply = match frame.get("error") {
                Some(err) => Err(err.clone()),
                None => Ok(frame.get("result").cloned().unwrap_or(Value::Null)),
            };
            let _ = tx.send(reply);
        }
    }
    // EOF or read error: fail every waiting request and close every stream.
    let mut pending = pending.lock().unwrap();
    pending.eof = true;
    pending.waiters.clear();
    pending.streams.clear();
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
