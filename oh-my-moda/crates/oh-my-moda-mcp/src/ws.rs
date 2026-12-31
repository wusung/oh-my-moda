//! WebSocket MCP 傳輸（D-087）：一條連線，每則文字訊息是一個 JSON-RPC 訊息。
//! 斷線後不自動重連：進行中的請求立即失敗，之後的請求回報連線已關閉。

mod upgrade;

use crate::client::{CLIENT_NAME, PROTOCOL_VERSION};
use crate::events::McpEventSink;
use crate::http::error::{truncate, Sanitizer, SHOWN_CHARS};
use crate::outcome::with_outcome;
use crate::reader::{handle_frame, Notifications, Pending, Reply};
use crate::server_error::McpServerError;
use crate::silence;
use crate::timeouts::McpTimeouts;
use anyhow::{anyhow, bail, Result};
use futures_util::{SinkExt, StreamExt};
use oh_my_moda_config::mcp::McpServer;
use serde_json::{json, Value};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tokio::sync::{mpsc, oneshot};
use tokio::task::JoinHandle;
use tokio_tungstenite::tungstenite::Message;
use upgrade::Socket;

/// 關閉連線時，等待送出 Close 的上限。
const CLOSE_GRACE: Duration = Duration::from_millis(500);

/// 一個 WebSocket MCP 伺服器連線。背景工作擁有 socket；要送出的訊息經 `outgoing` 交給它。
pub(crate) struct WsConnection {
    server: String,
    outgoing: mpsc::UnboundedSender<Message>,
    shared: Arc<Shared>,
    next_id: AtomicU64,
    clean: Arc<Sanitizer>,
    task: Mutex<Option<JoinHandle<()>>>,
    /// `tools/call` 的閒置上限；`None` 表示停用。
    idle: Option<Duration>,
}

/// 連線與背景工作共用的狀態。
struct Shared {
    pending: Mutex<Pending>,
    notifications: Notifications,
    /// 斷線或已呼叫 `shutdown`。
    closed: AtomicBool,
}

impl WsConnection {
    /// 建立連線並完成 `initialize` → `notifications/initialized`，整體受 `timeouts.startup` 限制。
    pub(crate) async fn connect(
        name: &str,
        config: &McpServer,
        timeouts: McpTimeouts,
        sink: Option<McpEventSink>,
    ) -> Result<(Self, Value)> {
        let limit = timeouts.startup;
        let handshake = async {
            let expanded = config.expanded();
            let headers = expanded.headers().iter().map(|(k, v)| (k.as_str(), v.as_str()));
            let clean = Arc::new(Sanitizer::new(expanded.redactor().clone(), headers));
            let socket = upgrade::open(name, config, &clean).await?;
            let mut conn = Self::start(name, socket, clean, sink);
            conn.idle = silence::limit_for(timeouts.idle, config.tool_timeout());
            let params = json!({
                "protocolVersion": PROTOCOL_VERSION,
                "capabilities": {},
                "clientInfo": {"name": CLIENT_NAME, "version": env!("CARGO_PKG_VERSION")},
            });
            let init = conn.request("initialize", params, limit, "MCP_TIMEOUT").await?;
            conn.notify("notifications/initialized", None).await?;
            Ok((conn, init))
        };
        match tokio::time::timeout(limit, handshake).await {
            Ok(result) => result,
            Err(_) => Err(timed_out(name, "initialize", limit, "MCP_TIMEOUT")),
        }
    }

    fn start(name: &str, socket: Socket, clean: Arc<Sanitizer>, sink: Option<McpEventSink>) -> Self {
        let (outgoing, queue) = mpsc::unbounded_channel();
        let notifications = Notifications { server: name.to_string(), sink, tools_changed: Arc::default() };
        let shared = Arc::new(Shared { pending: Mutex::default(), notifications, closed: AtomicBool::new(false) });
        // 背景工作只持有弱參照，否則連線釋放後佇列不會關閉。
        let task = tokio::spawn(run(socket, queue, outgoing.downgrade(), shared.clone()));
        Self { server: name.to_string(), outgoing, shared, next_id: AtomicU64::new(1), clean, task: Mutex::new(Some(task)), idle: None }
    }

    pub(crate) fn is_closed(&self) -> bool {
        self.shared.closed.load(Ordering::SeqCst)
    }

    pub(crate) fn take_tools_changed(&self) -> bool {
        self.shared.notifications.tools_changed.swap(false, Ordering::SeqCst)
    }

    /// 遮蔽字串中的展開值與標頭值。
    pub(crate) fn redact_value(&self, value: &mut Value) {
        match value {
            Value::String(s) => *s = self.clean.redact(s),
            Value::Array(items) => items.iter_mut().for_each(|v| self.redact_value(v)),
            Value::Object(map) => map.values_mut().for_each(|v| self.redact_value(v)),
            _ => {}
        }
    }

    /// 送出 Close 並結束背景工作；進行中的請求立即失敗。
    pub(crate) async fn shutdown(&self) {
        self.shared.closed.store(true, Ordering::SeqCst);
        let _ = self.outgoing.send(Message::Close(None));
        let task = self.task.lock().unwrap().take();
        if let Some(mut task) = task {
            if tokio::time::timeout(CLOSE_GRACE, &mut task).await.is_err() {
                task.abort();
            }
        }
        self.shared.fail_all();
    }

    /// 送出請求並等待同 `id` 的回應，受 `timeout` 限制。
    pub(crate) async fn request(&self, method: &str, params: Value, timeout: Duration, timeout_var: &str) -> Result<Value> {
        let id = self.next_id.fetch_add(1, Ordering::SeqCst);
        let (tx, rx) = oneshot::channel::<Reply>();
        {
            let mut pending = self.shared.pending.lock().unwrap();
            if pending.eof || self.is_closed() {
                return Err(self.not_running(method));
            }
            pending.waiters.insert(id, tx);
        }
        // 佇列已關閉時背景工作也已結束，等待者會立刻失敗。
        let _ = self.send(&json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params}));
        // 規格不允許取消 `initialize`。
        let cancel = (method != "initialize").then(|| Cancel { conn: self, id });
        let reply = async move {
            let _cancel = cancel;
            rx.await
        };
        let idle = self.idle.filter(|_| method == "tools/call");
        let outcome = tokio::time::timeout(timeout, silence::within(idle, &self.shared.pending, reply)).await;
        self.shared.pending.lock().unwrap().waiters.remove(&id);
        match outcome {
            Ok(Ok(Ok(Ok(result)))) => Ok(result),
            Ok(Ok(Ok(Err(error)))) => Err(self.rpc_error(method, &error)),
            Ok(Err(limit)) => Err(silence::error(&self.server, method, limit)),
            Ok(Ok(Err(_))) => bail!(with_outcome(
                format!("MCP server '{}' closed the WebSocket connection while handling '{method}'.", self.server),
                method
            )),
            Err(_) => Err(timed_out(&self.server, method, timeout, timeout_var)),
        }
    }

    /// 送出通知（不等待回應）。
    pub(crate) async fn notify(&self, method: &str, params: Option<Value>) -> Result<()> {
        let mut body = json!({"jsonrpc": "2.0", "method": method});
        if let Some(params) = params {
            body["params"] = params;
        }
        if self.is_closed() || !self.send(&body) {
            return Err(self.not_running(method));
        }
        Ok(())
    }

    pub(crate) fn rpc_error(&self, method: &str, err: &Value) -> anyhow::Error {
        let message = err.get("message").and_then(Value::as_str).unwrap_or("unknown error");
        anyhow::Error::new(McpServerError::RpcError {
            server: self.server.clone(),
            method: method.to_string(),
            code: err.get("code").and_then(Value::as_i64),
            message: truncate(&self.clean.clean(message), SHOWN_CHARS),
        })
    }

    fn send(&self, body: &Value) -> bool {
        self.outgoing.send(Message::text(body.to_string())).is_ok()
    }

    fn not_running(&self, method: &str) -> anyhow::Error {
        anyhow!("MCP server '{}' is not running (its WebSocket connection is closed); cannot send '{method}'", self.server)
    }
}

/// 請求逾時或被丟棄時送一次取消；已得到回應（等待者已移除）或連線已關閉時不送。
struct Cancel<'a> {
    conn: &'a WsConnection,
    id: u64,
}

impl Drop for Cancel<'_> {
    fn drop(&mut self) {
        let waiting = self.conn.shared.pending.lock().unwrap().waiters.remove(&self.id).is_some();
        if waiting && !self.conn.is_closed() {
            let params = json!({"requestId": self.id, "reason": "the request was abandoned by the client"});
            self.conn.send(&json!({"jsonrpc": "2.0", "method": "notifications/cancelled", "params": params}));
        }
    }
}

impl Drop for WsConnection {
    fn drop(&mut self) {
        if let Some(task) = self.task.lock().unwrap().take() {
            task.abort();
        }
    }
}

impl Shared {
    /// 標記斷線，並讓所有等待中的請求失敗。
    fn fail_all(&self) {
        self.closed.store(true, Ordering::SeqCst);
        let mut pending = self.pending.lock().unwrap();
        pending.eof = true;
        pending.waiters.clear();
        pending.streams.clear();
    }
}

fn timed_out(server: &str, method: &str, limit: Duration, var: &str) -> anyhow::Error {
    anyhow!(with_outcome(
        format!(
            "MCP server '{server}' timed out after {} ms waiting for '{method}' (override with {var} in milliseconds)",
            limit.as_millis()
        ),
        method
    ))
}

/// 背景工作：讀與寫同時進行，任一邊結束就關閉連線。
async fn run(
    socket: Socket,
    mut queue: mpsc::UnboundedReceiver<Message>,
    outgoing: mpsc::WeakUnboundedSender<Message>,
    shared: Arc<Shared>,
) {
    let (mut sink, mut stream) = socket.split();
    let write = async {
        while let Some(message) = queue.recv().await {
            let last = matches!(message, Message::Close(_));
            if sink.send(message).await.is_err() || last {
                break;
            }
        }
    };
    let read = async {
        // Ping 由 tungstenite 自動回覆。
        while let Some(Ok(message)) = stream.next().await {
            match message {
                Message::Text(text) => {
                    let Ok(frame) = serde_json::from_str::<Value>(&text) else { continue };
                    if let Some(reply) = handle_frame(&frame, &shared.pending, &shared.notifications) {
                        if let Some(outgoing) = outgoing.upgrade() {
                            let _ = outgoing.send(Message::text(reply.to_string()));
                        }
                    }
                }
                Message::Close(_) => break,
                _ => {}
            }
        }
    };
    tokio::select! {
        _ = write => {}
        _ = read => {}
    }
    shared.fail_all();
}
