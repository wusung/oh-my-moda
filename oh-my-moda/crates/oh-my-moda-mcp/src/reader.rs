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
use tokio::io::AsyncReadExt;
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
    pub(crate) prompts_changed: Arc<AtomicBool>,
}

/// stdout 單行的上限（16 MiB）：超過就中止該伺服器的連線並回報原因。
const MAX_LINE_BYTES: usize = 16 * 1024 * 1024;

pub(crate) async fn run(
    stdout: ChildStdout,
    stdin: SharedStdin,
    pending: Arc<std::sync::Mutex<Pending>>,
    notifications: Notifications,
    closed: Arc<AtomicBool>,
) {
    // 逐位元組讀取：不可先整行讀進記憶體再檢查長度（D-403 條文 3）。
    let mut stream = stdout;
    let mut buf = [0u8; 4096];
    let mut line = Vec::with_capacity(256);
    let mut over = false; // 目前這一行已超過上限，後續位元丟棄直到換行
    let mut aborted = false;
    loop {
        let n = match stream.read(&mut buf).await {
            Ok(0) => break, // EOF
            Ok(n) => n,
            Err(_) => break, // 讀取錯誤：結束
        };
        for &b in &buf[..n] {
            if b == b'\n' {
                if !over && !line.is_empty() {
                    let s = String::from_utf8_lossy(&line);
                    let s = s.trim_end_matches(|c| c == '\r');
                    if !s.is_empty() {
                        let Ok(frame) = serde_json::from_str::<Value>(s.as_ref()) else {
                            continue; // non-JSON noise on stdout is ignored
                        };
                        if let Some(reply) = handle_frame(&frame, &pending, &notifications) {
                            let _ = write_line(&stdin, &reply).await;
                        }
                    }
                }
                line.clear();
                over = false;
            } else if !over {
                if line.len() < MAX_LINE_BYTES {
                    line.push(b);
                } else {
                    over = true;
                    aborted = true;
                }
            }
        }
        if aborted {
            break;
        }
    }
    // EOF or read error or line-limit abort: fail every waiting request and close every stream.
    let mut pending = pending.lock().unwrap();
    pending.eof = true;
    if aborted {
        closed.store(true, Ordering::SeqCst);
        // 錯誤訊息不含伺服器送來的內容（只含伺服器名稱與上限本身）。
        let reason = json!({
            "jsonrpc": "2.0",
            "error": {
                "code": -32000,
                "message": format!(
                    "MCP server '{}' aborted: a single stdout line exceeded the {} byte limit",
                    notifications.server, MAX_LINE_BYTES,
                ),
            },
        });
        for (_id, tx) in pending.waiters.drain() {
            let _ = tx.send(Err(reason.clone()));
        }
    }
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
        if method == "notifications/prompts/list_changed" {
            self.prompts_changed.store(true, Ordering::SeqCst);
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
