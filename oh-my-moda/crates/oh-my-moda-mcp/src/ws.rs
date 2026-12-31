//! WebSocket MCP 傳輸（D-087）。
//! 用 reqwest 發送 HTTP GET 升級請求（`ws`→`http`、`wss`→`https`），取得 upgraded socket 後
//! 交給 `tokio_tungstenite::WebSocketStream`，沿用既有 TLS、代理與轉址政策。
//! 不做自動重連（lead：寫進使用說明）。

use crate::client::PROTOCOL_VERSION;
use crate::events::McpEventSink;
use crate::reader::{handle_frame, Notifications, Pending};
use crate::timeouts::McpTimeouts;
use anyhow::{anyhow, bail, Result};
use base64::engine::{general_purpose::STANDARD, Engine as _};
use futures_util::{SinkExt, StreamExt};
use oh_my_moda_config::mcp::McpServer;
use oh_my_moda_config::mcp_expand::{without_defaults, Redactor};
use oh_my_moda_model::tls::{describe_error, mcp_client_builder};
use reqwest::header::{HeaderMap, HeaderName, HeaderValue, CONNECTION, SEC_WEBSOCKET_ACCEPT, SEC_WEBSOCKET_KEY, SEC_WEBSOCKET_PROTOCOL, UPGRADE};
use serde_json::{json, Value};
use sha1::{Digest, Sha1};
use std::marker::Unpin;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Arc;
use std::time::Duration;
use tokio::io::{AsyncRead, AsyncWrite};
use tokio::sync::{mpsc, Mutex, Notify};
use tokio_tungstenite::{WebSocketStream, tungstenite::protocol::Role, tungstenite::Message};

const WS_GUID: &str = "258EAFA5-E914-47DA-95CA-C5AB0DC85B11";
const WS_PROTOCOL: &str = "mcp";

/// ommd 自己決定、設定不得覆寫的標頭（小寫）。
const RESERVED: &[&str] = &[
    "accept",
    "content-type",
    "mcp-session-id",
    "mcp-protocol-version",
    "mcp-method",
    "mcp-name",
    "host",
    "content-length",
    "transfer-encoding",
    "connection",
];

static WS_KEY_COUNTER: AtomicU64 = AtomicU64::new(0);

fn make_ws_key() -> String {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(0);
    let n = WS_KEY_COUNTER.fetch_add(1, Ordering::Relaxed);
    let mut bytes = [0u8; 16];
    bytes[..8].copy_from_slice(&now.to_le_bytes());
    bytes[8..].copy_from_slice(&n.to_le_bytes());
    STANDARD.encode(bytes)
}

/// `Sec-WebSocket-Accept` = base64(sha1(key + GUID)).
fn make_ws_accept(key: &str) -> String {
    let mut hasher = Sha1::new();
    hasher.update(key.as_bytes());
    hasher.update(WS_GUID.as_bytes());
    STANDARD.encode(hasher.finalize())
}

/// 一個 WebSocket MCP 伺服器連線。
///
/// 背景工作擁有 `WebSocketStream`：讀取 frame、回覆 ping、將收到的 JSON-RPC frame
/// 派給 `handle_frame`（與 stdio 共用），將回覆送回寫入端。寫入端以
/// `mpsc` channel 保護，所有送出的訊息經此頻道。
pub(crate) struct WsConnection {
    server: String,
    /// 寫入端；`None` 表示已關閉。
    tx: Arc<Mutex<Option<mpsc::UnboundedSender<Message>>>>,
    pending: Arc<std::sync::Mutex<Pending>>,
    next_id: AtomicU64,
    closed: AtomicBool,
    redactor: Redactor,
    /// 喚醒進行中的請求（shutdown）。
    stop: Arc<Notify>,
}

impl WsConnection {
    /// 建立連線並完成 `initialize` → `notifications/initialized`，整體受
    /// `timeouts.startup` 限制。
    pub(crate) async fn connect(
        name: &str,
        config: &McpServer,
        timeouts: McpTimeouts,
        sink: Option<McpEventSink>,
    ) -> Result<(Self, Value)> {
        let expanded = config.expanded();
        let url = expanded.url().unwrap_or_default().to_string();
        let raw_url = without_defaults(config.entry().url.as_deref().unwrap_or_default());
        let http_url = match url.as_str() {
            u if u.starts_with("ws://") => u.replacen("ws://", "http://", 1),
            u if u.starts_with("wss://") => u.replacen("wss://", "https://", 1),
            _ => {
                bail!("MCP server '{name}' has url '{raw_url}', which is not a ws or wss address; it was not contacted")
            }
        };
        let _parsed = reqwest::Url::parse(&http_url).map_err(|e| {
            anyhow!("MCP server '{name}': invalid url '{raw_url}', it was not contacted: {e}")
        })?;
        let mut headers = HeaderMap::new();
        for (header_name, header_value) in expanded.headers() {
            let lower = header_name.to_ascii_lowercase();
            if RESERVED.contains(&lower.as_str()) || lower.starts_with("mcp-param-") {
                continue;
            }
            let header = HeaderName::from_bytes(header_name.as_bytes())
                .map_err(|_| anyhow!("MCP server '{name}': invalid header name '{header_name}' in 'headers'"))?;
            let value = HeaderValue::from_str(header_value)
                .map_err(|_| anyhow!("MCP server '{name}': header '{header_name}' has an invalid value in 'headers'"))?;
            headers.append(header, value);
        }
        headers.insert(CONNECTION, HeaderValue::from_static("upgrade"));
        headers.insert(UPGRADE, HeaderValue::from_static("websocket"));
        headers.insert(HeaderName::from_static("sec-websocket-version"), HeaderValue::from_static("13"));
        let key = make_ws_key();
        let accept = make_ws_accept(&key);
        headers.insert(SEC_WEBSOCKET_KEY, HeaderValue::from_str(&key)?);
        headers.insert(SEC_WEBSOCKET_PROTOCOL, HeaderValue::from_static(WS_PROTOCOL));

        let client = mcp_client_builder()
            .http1_only()
            .build()
            .map_err(|e| anyhow!("MCP server '{name}': could not create the HTTP client: {}", describe_error(&e)))?;
        let resp = tokio::time::timeout(timeouts.startup, client.get(http_url).headers(headers).send()).await
            .map_err(|_| {
                anyhow!("MCP server '{name}' timed out waiting for WebSocket upgrade (override with MCP_TIMEOUT in milliseconds)")
            })?
            .map_err(|e| anyhow!("MCP server '{name}' WebSocket upgrade request failed: {}", describe_error(&e)))?;
        let status = resp.status();
        if status.as_u16() != 101 {
            bail!("MCP server '{name}' WebSocket upgrade failed: HTTP {status}")
        }
        let accept_actual = resp.headers().get(SEC_WEBSOCKET_ACCEPT).and_then(|v| v.to_str().ok()).unwrap_or("");
        if accept_actual != accept {
            bail!("MCP server '{name}' WebSocket upgrade failed: invalid Sec-WebSocket-Accept")
        }
        let upgraded = resp.upgrade().await
            .map_err(|e| anyhow!("MCP server '{name}' WebSocket upgrade failed: {}", e.to_string()))?;
        let ws = WebSocketStream::from_raw_socket(upgraded, Role::Client, None).await;

        let (tx_channel, mut rx) = mpsc::unbounded_channel::<Message>();
        let tx = Arc::new(Mutex::new(Some(tx_channel)));
        let pending = Arc::new(std::sync::Mutex::new(Pending::default()));
        let notifications = Arc::new(Notifications {
            server: name.to_string(),
            sink,
            tools_changed: Arc::new(AtomicBool::new(false)),
        });
        let conn = WsConnection {
            server: name.to_string(),
            tx: tx.clone(),
            pending: pending.clone(),
            next_id: AtomicU64::new(1),
            closed: AtomicBool::new(false),
            redactor: expanded.redactor().clone(),
            stop: Arc::new(Notify::new()),
        };
        let stop = conn.stop.clone();
        let _reader = tokio::spawn(async move {
            let mut ws: WebSocketStream<_> = ws;
            let mut rx = rx;
            let pending = pending.clone();
            let notifications = notifications.clone();
            let tx = tx.clone();
            loop {
                tokio::select! {
                    biased;
                    msg = rx.recv() => {
                        match msg {
                            Some(msg) => {
                                if ws.send(msg).await.is_err() { break; }
                            }
                            None => break,
                        }
                    }
                    frame = ws.next() => {
                        match frame {
                            Some(Ok(msg)) => match msg {
                                Message::Text(text) => {
                                    if let Ok(frame) = serde_json::from_str::<Value>(&text) {
                                        if let Some(reply) = handle_frame(&frame, &pending, &notifications) {
                                            let _ = tx.lock().await.as_ref().and_then(|t| t.send(Message::Text(reply.to_string().into())).ok());
                                        }
                                    }
                                }
                                Message::Ping(payload) => {
                                    let _ = tx.lock().await.as_ref().and_then(|t| t.send(Message::Pong(payload.into())).ok());
                                }
                                Message::Pong(_) => {}
                                Message::Close(_) => break,
                                Message::Binary(_) => {}
                                Message::Frame(_) => {}
                            },
                            Some(Err(_)) => break,
                            None => break,
                        }
                    }
                    _ = stop.notified() => break,
                }
            }
            // 連線斷線：失敗所有等待中的請求。
            let _ = tx.lock().await.take();
            let mut pending = pending.lock().unwrap();
            pending.eof = true;
            pending.waiters.clear();
        });

        // Handshake：initialize → notifications/initialized。
        let init = conn.request_within_raw("initialize", json!({"protocolVersion": PROTOCOL_VERSION, "capabilities": {}}), timeouts.startup, "MCP_TIMEOUT").await?;
        conn.notify("notifications/initialized", None).await?;
        Ok((conn, init))
    }

    /// 是否已關閉。
    pub(crate) fn is_closed(&self) -> bool {
        self.closed.load(Ordering::SeqCst)
    }

    /// WebSocket 連線不視為新版 MCP。
    pub(crate) fn is_modern(&self) -> bool {
        false
    }

    /// 是否有 `notifications/tools/list_changed`（WebSocket 不支援）。
    pub(crate) fn take_tools_changed(&self) -> bool {
        false
    }

    /// 遮蔽字串中的展開值（不含標頭、網址帳密）。
    pub(crate) fn redact_value(&self, value: &mut serde_json::Value) {
        redact_value_recursive(value, &self.redactor);
    }

    /// 關閉：停止背景工作，讓寫入端關閉（背景工作的 `rx.recv()` 會回 `None` 並結束），
    /// 並失敗所有等待中的請求。
    pub(crate) async fn shutdown(&self) {
        self.closed.store(true, Ordering::SeqCst);
        self.stop.notify_waiters();
        let _ = self.tx.lock().await.take();
    }

    /// 送出 JSON-RPC 請求並等待回應（受 `timeout` 限制）。
    pub(crate) async fn request(&self, method: &str, params: Value, timeout: Duration, timeout_var: &str) -> Result<Value> {
        self.request_within_raw(method, params, timeout, timeout_var).await
    }

    /// 送出 JSON-RPC 請求並等待回應（受 `timeout` 限制，保留錯誤型別）。
    pub(crate) async fn request_within_raw(
        &self,
        method: &str,
        params: Value,
        timeout: Duration,
        timeout_var: &str,
    ) -> Result<Value> {
        if self.is_closed() {
            bail!("MCP server '{}' is not running (it was shut down); cannot send '{}'", self.server, method);
        }
        let id = self.next_id.fetch_add(1, Ordering::SeqCst);
        let msg = json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params});
        let (tx, rx) = tokio::sync::oneshot::channel();
        {
            let mut pending = self.pending.lock().unwrap();
            if pending.eof {
                bail!("MCP server '{}' is not running (its connection closed earlier); cannot send '{}'", self.server, method);
            }
            pending.waiters.insert(id, tx);
        }
        {
            let ws_tx = self.tx.lock().await;
            let Some(ws_tx) = ws_tx.as_ref() else {
                self.pending.lock().unwrap().waiters.remove(&id);
                bail!("MCP server '{}' is not running (it was shut down); cannot send '{}'", self.server, method);
            };
            if ws_tx.send(Message::Text(msg.to_string().into())).is_err() {
                self.pending.lock().unwrap().waiters.remove(&id);
                bail!("MCP server '{}' request '{}' failed: connection closed", self.server, method);
            }
        }
        let outcome = tokio::time::timeout(timeout, rx).await;
        match outcome {
            Ok(Ok(reply)) => match reply {
                Ok(result) => Ok(result),
                Err(err) => Err(self.rpc_error(method, &err)),
            },
            Ok(Err(_)) => {
                self.pending.lock().unwrap().waiters.remove(&id);
                bail!("MCP server '{}' request '{}' failed: connection closed", self.server, method);
            }
            Err(_) => {
                self.pending.lock().unwrap().waiters.remove(&id);
                bail!(crate::outcome::with_outcome(
                    format!(
                        "MCP server '{}' timed out after {} ms waiting for '{}' (override with {} in milliseconds)",
                        self.server,
                        timeout.as_millis(),
                        method,
                        timeout_var
                    ),
                    method
                ))
            }
        }
    }

    /// 送出通知（不等待回應）。
    pub(crate) async fn notify(&self, method: &str, params: Option<Value>) -> Result<()> {
        if self.is_closed() {
            bail!("MCP server '{}' is not running (it was shut down); cannot send '{}'", self.server, method);
        }
        let mut body = json!({"jsonrpc": "2.0", "method": method});
        if let Some(p) = params {
            body["params"] = p;
        }
        let ws_tx = self.tx.lock().await;
        let Some(ws_tx) = ws_tx.as_ref() else {
            bail!("MCP server '{}' is not running (it was shut down); cannot send '{}'", self.server, method);
        };
        ws_tx.send(Message::Text(body.to_string().into())).map_err(|e| {
            anyhow!("MCP server '{}' notification '{}' failed: {}", self.server, method, e)
        })
    }

    fn rpc_error(&self, method: &str, err: &Value) -> anyhow::Error {
        let message = err.get("message").and_then(Value::as_str).unwrap_or("unknown error");
        let message = self.redactor.redact(message);
        let code = err.get("code").map(Value::to_string).unwrap_or_else(|| "?".into());
        anyhow!("MCP server '{}' returned an error for '{}': {} (code {})", self.server, method, message, code)
    }
}

fn redact_value_recursive(value: &mut Value, redactor: &Redactor) {
    match value {
        Value::String(s) => *s = redactor.redact(s),
        Value::Array(items) => items.iter_mut().for_each(|v| redact_value_recursive(v, redactor)),
        Value::Object(map) => map.values_mut().for_each(|v| redact_value_recursive(v, redactor)),
        _ => {}
    }
}
