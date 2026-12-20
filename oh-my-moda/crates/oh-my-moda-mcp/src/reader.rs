//! Background task that owns an MCP server's stdout and dispatches every
//! JSON-RPC frame: responses to their waiting request, server requests to a
//! minimal reply, notifications to the optional event sink (SA-267).

use crate::connection::{write_line, SharedStdin};
use crate::events::{McpEvent, McpEventSink};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::sync::Arc;
use tokio::io::{AsyncBufReadExt, BufReader};
use tokio::process::ChildStdout;
use tokio::sync::oneshot;

/// A JSON-RPC response: `Ok(result)` or `Err(error object)`.
pub(crate) type Reply = Result<Value, Value>;

/// Requests waiting for a response, keyed by JSON-RPC `id`. Once `eof` is
/// set no waiter is registered any more (the request fails immediately).
#[derive(Default)]
pub(crate) struct Pending {
    pub(crate) waiters: HashMap<u64, oneshot::Sender<Reply>>,
    pub(crate) eof: bool,
    /// Set by `notifications/tools/list_changed` (SA-305 FR-287-11); cleared
    /// by [`crate::McpClient::take_tools_changed`].
    pub(crate) tools_changed: bool,
}

pub(crate) async fn run(
    server: String,
    stdout: ChildStdout,
    stdin: SharedStdin,
    pending: Arc<std::sync::Mutex<Pending>>,
    sink: Option<McpEventSink>,
) {
    let mut lines = BufReader::new(stdout).lines();
    while let Ok(Some(line)) = lines.next_line().await {
        let Ok(frame) = serde_json::from_str::<Value>(line.trim()) else {
            continue; // non-JSON noise on stdout is ignored
        };
        if let Some(method) = frame.get("method") {
            match frame.get("id") {
                Some(req_id) => {
                    let reply = server_request_reply(req_id, method);
                    let _ = write_line(&stdin, &reply).await;
                }
                None => {
                    if method.as_str() == Some("notifications/tools/list_changed") {
                        pending.lock().unwrap().tools_changed = true;
                    }
                    notify_sink(&server, sink.as_ref(), method, &frame)
                }
            }
            continue;
        }
        let Some(id) = frame.get("id").and_then(Value::as_u64) else {
            continue;
        };
        // No waiter: stale response to an earlier, timed-out request.
        if let Some(tx) = pending.lock().unwrap().waiters.remove(&id) {
            let reply = match frame.get("error") {
                Some(err) => Err(err.clone()),
                None => Ok(frame.get("result").cloned().unwrap_or(Value::Null)),
            };
            let _ = tx.send(reply);
        }
    }
    // EOF or read error: fail every waiting request (their senders drop).
    let mut pending = pending.lock().unwrap();
    pending.eof = true;
    pending.waiters.clear();
}

fn notify_sink(server: &str, sink: Option<&McpEventSink>, method: &Value, frame: &Value) {
    let (Some(sink), Some(method)) = (sink, method.as_str()) else {
        return;
    };
    let params = frame.get("params").cloned().unwrap_or(Value::Null);
    if let Some(event) = McpEvent::from_notification(server, method, &params) {
        sink(event);
    }
}

fn server_request_reply(id: &Value, method: &Value) -> Value {
    if method.as_str() == Some("ping") {
        json!({"jsonrpc": "2.0", "id": id, "result": {}})
    } else {
        json!({"jsonrpc": "2.0", "id": id, "error": {"code": -32601, "message": "Method not found"}})
    }
}
