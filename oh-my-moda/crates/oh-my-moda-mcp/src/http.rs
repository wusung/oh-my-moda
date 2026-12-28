//! Streamable HTTP 傳輸（REQ-319 第一批，FR-319-01～07、10～12、14）。
//! 每則 JSON-RPC 訊息一個 POST；回應可為 JSON 或 SSE。GET 推送串流、重試、接續、OAuth 不在本批。

mod error;
mod headers;
mod session;
mod sse;

use crate::events::McpEventSink;
use crate::reader::{Notifications, Reply};
use crate::timeouts::McpTimeouts;
use anyhow::{anyhow, bail, Result};
use error::Sanitizer;
use oh_my_moda_config::mcp::McpServer;
use oh_my_moda_config::mcp_expand::without_defaults;
use oh_my_moda_model::tls::{describe_error, mcp_client_builder, mcp_redirect_refused};
use reqwest::header::{HeaderMap, ACCEPT, CONTENT_TYPE};
use reqwest::Url;
use serde_json::{json, Value};
use session::Session;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex as StdMutex};
use std::time::Duration;
use tokio::sync::{Mutex, Notify};

/// 單一 JSON 回應與單一 SSE 事件的上限（FR-319-11）。
const MAX_RESPONSE_BYTES: usize = 16 * 1024 * 1024;
/// 錯誤回應本體最多讀取的位元組數（FR-319-11）。
const MAX_ERROR_BODY_BYTES: usize = 64 * 1024;
const ACCEPT_VALUE: &str = "application/json, text/event-stream";
const NOT_SENT_NOTE: &str = "The outcome is unknown: the tool may have run. Check before calling it again.";

/// 一次 POST 的失敗：HTTP 狀態碼（與本體）或已說明好的錯誤。
enum Failure {
    Status(u16, String),
    Other(anyhow::Error),
}

/// 一個遠端 MCP 伺服器的 HTTP 連線。
pub(crate) struct HttpConnection {
    server: String,
    /// 展開後的網址；只用於連線，不輸出。
    url: String,
    client: reqwest::Client,
    headers: HeaderMap,
    /// 設定中是否有 `Authorization`（決定 401／403 的說明）。
    configured_auth: bool,
    /// `roots/list` 回覆的工作目錄（`file://` 網址）。
    roots_uri: String,
    session: StdMutex<Session>,
    /// 同一時間只允許一個重新初始化；只包住 `initialize`，不包住一般請求。
    reinit: Mutex<()>,
    next_id: AtomicU64,
    closed: AtomicBool,
    /// 喚醒進行中的請求（shutdown）。
    stop: Notify,
    notifications: Notifications,
    clean: Sanitizer,
}

impl HttpConnection {
    /// 建立連線並完成 `initialize` → `notifications/initialized`，整體受 `timeouts.startup` 限制。
    pub(crate) async fn connect(
        name: &str,
        config: &McpServer,
        timeouts: McpTimeouts,
        sink: Option<McpEventSink>,
    ) -> Result<(Self, Value)> {
        let expanded = config.expanded();
        let display_url = without_defaults(config.entry().url.as_deref().unwrap_or_default());
        let url = expanded.url().unwrap_or_default().to_string();
        match Url::parse(&url) {
            Ok(parsed) if matches!(parsed.scheme(), "http" | "https") => {}
            _ => bail!("MCP server '{name}' has url '{display_url}', which is not an http or https address; it was not contacted"),
        }
        let headers = headers::build(expanded.headers()).map_err(|e| anyhow!("MCP server '{name}': {e}"))?;
        let client = mcp_client_builder()
            .build()
            .map_err(|e| anyhow!("MCP server '{name}': could not create the HTTP client: {}", describe_error(&e)))?;
        let cwd = std::env::current_dir().unwrap_or_default();
        let roots_uri = Url::from_file_path(&cwd).map(|u| u.to_string()).unwrap_or_else(|_| "file:///".to_string());
        let conn = Self {
            server: name.to_string(),
            url,
            client,
            headers,
            configured_auth: expanded.headers().keys().any(|k| k.eq_ignore_ascii_case("authorization")),
            roots_uri,
            session: StdMutex::default(),
            reinit: Mutex::new(()),
            next_id: AtomicU64::new(1),
            closed: AtomicBool::new(false),
            stop: Notify::new(),
            notifications: Notifications {
                server: name.to_string(),
                sink,
                tools_changed: Arc::new(AtomicBool::new(false)),
            },
            clean: Sanitizer::new(expanded.redactor().clone(), expanded.headers().values().map(String::as_str)),
        };
        let init = match tokio::time::timeout(timeouts.startup, conn.handshake()).await {
            Ok(result) => result?,
            Err(_) => bail!(
                "MCP server '{}' timed out after {} ms waiting for 'initialize' (override with MCP_TIMEOUT in milliseconds)",
                name,
                timeouts.startup.as_millis()
            ),
        };
        Ok((conn, init))
    }

    /// `initialize`（不帶 session）→ 記下 session id 與協商版本 → `notifications/initialized`。
    /// 首次連線與 404 後的重新初始化共用。
    async fn handshake(&self) -> Result<Value> {
        let params = json!({
            "protocolVersion": session::PROTOCOL_VERSION,
            "capabilities": {"roots": {}},
            "clientInfo": {"name": crate::CLIENT_NAME, "version": env!("CARGO_PKG_VERSION")},
        });
        let id = self.next_id.fetch_add(1, Ordering::SeqCst);
        let body = json!({"jsonrpc": "2.0", "id": id, "method": "initialize", "params": params});
        let (reply, new_session) = self
            .exchange("initialize", id, &body, &Session::default())
            .await
            .map_err(|f| self.failure("initialize", f))?;
        let result = reply.map_err(|e| self.rpc_error("initialize", &e))?;
        let version = session::negotiated(result["protocolVersion"].as_str().unwrap_or_default())
            .map_err(|e| anyhow!("MCP server '{}': {}", self.server, self.clean.clean(&e)))?;
        {
            let mut s = self.session.lock().unwrap();
            s.id = new_session;
            s.version = Some(version);
            s.generation += 1;
        }
        self.notify("notifications/initialized", None).await?;
        Ok(result)
    }

    pub(crate) fn is_closed(&self) -> bool {
        self.closed.load(Ordering::SeqCst)
    }

    pub(crate) fn take_tools_changed(&self) -> bool {
        self.notifications.tools_changed.swap(false, Ordering::SeqCst)
    }

    /// 遮蔽字串中的展開值與標頭值（不含控制字元處理）。
    pub(crate) fn redact_value(&self, value: &mut Value) {
        match value {
            Value::String(s) => *s = self.clean.redact(s),
            Value::Array(items) => items.iter_mut().for_each(|v| self.redact_value(v)),
            Value::Object(map) => map.values_mut().for_each(|v| self.redact_value(v)),
            _ => {}
        }
    }

    /// 標記關閉並喚醒進行中的請求。不送 DELETE，不等待（NFR-319-04）。
    pub(crate) async fn shutdown(&self) {
        self.closed.store(true, Ordering::SeqCst);
        self.stop.notify_waiters();
    }

    /// 送出請求並等待同 `id` 的回應，整體受 `timeout` 限制。
    pub(crate) async fn request(&self, method: &str, params: Value, timeout: Duration, timeout_var: &str) -> Result<Value> {
        if self.is_closed() {
            bail!("MCP server '{}' is not running (it was shut down); cannot send '{}'", self.server, method);
        }
        let id = self.next_id.fetch_add(1, Ordering::SeqCst);
        let body = json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params});
        let stopped = self.stop.notified();
        let outcome = tokio::select! {
            r = tokio::time::timeout(timeout, self.send_with_session(method, id, &body)) => r,
            _ = stopped => bail!("MCP server '{}' was shut down while '{}' was in progress", self.server, method),
        };
        match outcome {
            Err(_elapsed) => bail!(
                "MCP server '{}' timed out after {} ms waiting for '{}' (override with {} in milliseconds)",
                self.server,
                timeout.as_millis(),
                method,
                timeout_var
            ),
            Ok(Ok(Ok(result))) => Ok(result),
            Ok(Ok(Err(rpc_error))) => Err(self.rpc_error(method, &rpc_error)),
            Ok(Err(failure)) => Err(self.failure(method, failure)),
        }
    }

    /// 送出通知；任何 2xx 都算成功。
    pub(crate) async fn notify(&self, method: &str, params: Option<Value>) -> Result<()> {
        if self.is_closed() {
            bail!("MCP server '{}' is not running (it was shut down); cannot send '{}'", self.server, method);
        }
        let mut body = json!({"jsonrpc": "2.0", "method": method});
        if let Some(p) = params {
            body["params"] = p;
        }
        let session = self.snapshot();
        self.send_plain(method, &body, &session).await.map_err(|f| self.failure(method, f))
    }

    /// 請求；遇到帶 session 的 404 時重新初始化並重送一次（FR-319-05、FR-319-10）。
    async fn send_with_session(&self, method: &str, id: u64, body: &Value) -> Result<Reply, Failure> {
        let session = self.snapshot();
        let seen = session.generation;
        match self.exchange(method, id, body, &session).await {
            Err(Failure::Status(404, _)) if session.id.is_some() => {
                self.reinitialize(seen).await.map_err(Failure::Other)?;
                match self.exchange(method, id, body, &self.snapshot()).await {
                    Err(Failure::Status(404, _)) => {
                        Err(Failure::Other(anyhow!("MCP server '{}' session expired", self.server)))
                    }
                    other => other.map(|(reply, _)| reply),
                }
            }
            other => other.map(|(reply, _)| reply),
        }
    }

    /// 只有一個請求做重新初始化：取得鎖後若世代已變，表示別人已完成，直接用新的 session。
    async fn reinitialize(&self, seen: u64) -> Result<()> {
        let _guard = self.reinit.lock().await;
        if self.session.lock().unwrap().generation != seen {
            return Ok(());
        }
        self.handshake().await.map(|_| ())
    }

    fn snapshot(&self) -> Session {
        self.session.lock().unwrap().clone()
    }

    /// POST 一則請求，讀取回應（JSON 或 SSE）直到同 `id` 的回應到達。
    async fn exchange(&self, method: &str, id: u64, body: &Value, session: &Session) -> Result<(Reply, Option<String>), Failure> {
        let mut resp = self.post(body, session).send().await.map_err(|e| Failure::Other(self.send_error(method, e, false)))?;
        let new_session = resp
            .headers()
            .get("mcp-session-id")
            .and_then(|v| v.to_str().ok())
            .map(str::to_string);
        let status = resp.status();
        if !status.is_success() {
            let body = read_capped(&mut resp, MAX_ERROR_BODY_BYTES).await.map(|c| String::from_utf8_lossy(&c.bytes).into_owned());
            return Err(Failure::Status(status.as_u16(), body.unwrap_or_default()));
        }
        let content_type = resp.headers().get(CONTENT_TYPE).and_then(|v| v.to_str().ok()).unwrap_or_default();
        let reply = match headers::media_type(content_type).as_str() {
            "application/json" => self.read_json(&mut resp, method, id).await?,
            "text/event-stream" => self.read_sse(&mut resp, method, id, session).await?,
            other => {
                let shown = self.clean.clean(other);
                return Err(Failure::Other(anyhow!("MCP server '{}': Unexpected content type: {shown}", self.server)));
            }
        };
        Ok((reply, new_session))
    }

    async fn read_json(&self, resp: &mut reqwest::Response, method: &str, id: u64) -> Result<Reply, Failure> {
        let captured = read_capped(resp, MAX_RESPONSE_BYTES).await.map_err(|e| Failure::Other(self.send_error(method, e, true)))?;
        if captured.truncated {
            return Err(Failure::Other(anyhow!(
                "MCP server '{}' sent a response to '{}' larger than 16 MB; the call was stopped. {NOT_SENT_NOTE}",
                self.server,
                method
            )));
        }
        let frame: Value = serde_json::from_slice(&captured.bytes)
            .map_err(|_| Failure::Other(anyhow!("MCP server '{}' sent invalid JSON for '{}'", self.server, method)))?;
        let frames = match frame {
            Value::Array(items) => items,
            single => vec![single],
        };
        frames
            .iter()
            .find(|f| f["id"].as_u64() == Some(id) && (f.get("result").is_some() || f.get("error").is_some()))
            .map(reply_of)
            .ok_or_else(|| Failure::Other(self.no_answer(method)))
    }

    async fn read_sse(&self, resp: &mut reqwest::Response, method: &str, id: u64, session: &Session) -> Result<Reply, Failure> {
        let mut parser = sse::Parser::default();
        loop {
            let chunk = resp.chunk().await.map_err(|e| Failure::Other(self.send_error(method, e, true)))?;
            let Some(chunk) = chunk else { break };
            let events = parser
                .feed(&chunk)
                .map_err(|e| Failure::Other(anyhow!("MCP server '{}': {e}; the call was stopped. {NOT_SENT_NOTE}", self.server)))?;
            for event in events {
                let Ok(frame) = serde_json::from_str::<Value>(&event.data) else { continue };
                if let Some(frame_method) = frame.get("method") {
                    match frame.get("id") {
                        Some(req_id) => self.answer(req_id, frame_method.as_str().unwrap_or_default(), session).await,
                        None => self.notifications.deliver(frame_method, &frame),
                    }
                    continue;
                }
                if frame["id"].as_u64() == Some(id) && (frame.get("result").is_some() || frame.get("error").is_some()) {
                    return Ok(reply_of(&frame));
                }
            }
        }
        Err(Failure::Other(self.no_answer(method)))
    }

    /// 回覆伺服器送來的請求（FR-319-04）。失敗只寫 debug log，不影響等待中的呼叫。
    async fn answer(&self, id: &Value, method: &str, session: &Session) {
        let reply = match method {
            "ping" => json!({"jsonrpc": "2.0", "id": id, "result": {}}),
            "roots/list" => json!({"jsonrpc": "2.0", "id": id, "result": {"roots": [{"uri": self.roots_uri, "name": "workspace"}]}}),
            _ => json!({"jsonrpc": "2.0", "id": id, "error": {"code": -32601, "message": "Method not found"}}),
        };
        if let Err(failure) = self.send_plain("reply", &reply, session).await {
            let err = self.failure(method, failure);
            oh_my_moda_config::debug::log("mcp", format!("MCP server {:?}: reply to '{method}' failed: {err:#}", self.server));
        }
    }

    /// 送出不需要回應內容的 POST（通知、伺服器請求的回覆）；任何 2xx 都算成功。
    async fn send_plain(&self, method: &str, body: &Value, session: &Session) -> Result<(), Failure> {
        let mut resp = self.post(body, session).send().await.map_err(|e| Failure::Other(self.send_error(method, e, false)))?;
        let status = resp.status();
        if status.is_success() {
            return Ok(());
        }
        let text = read_capped(&mut resp, MAX_ERROR_BODY_BYTES).await.map(|c| String::from_utf8_lossy(&c.bytes).into_owned());
        Err(Failure::Status(status.as_u16(), text.unwrap_or_default()))
    }

    /// 每個請求共用的標頭：設定的 `headers`、`Accept`、協定版本、session。
    fn post(&self, body: &Value, session: &Session) -> reqwest::RequestBuilder {
        let mut req = self.client.post(self.url.as_str()).headers(self.headers.clone()).header(ACCEPT, ACCEPT_VALUE).json(body);
        if let Some(version) = &session.version {
            req = req.header("MCP-Protocol-Version", version.as_str());
        }
        if let Some(id) = &session.id {
            req = req.header("Mcp-Session-Id", id.as_str());
        }
        req
    }

    fn failure(&self, method: &str, failure: Failure) -> anyhow::Error {
        match failure {
            Failure::Other(err) => err,
            Failure::Status(code @ (401 | 403), _) => {
                if self.configured_auth {
                    anyhow!(
                        "MCP server '{}' rejected the Authorization header in its config (HTTP {code}); check the 'headers' setting",
                        self.server
                    )
                } else {
                    anyhow!(
                        "MCP server '{}' needs you to sign in (HTTP {code}): set an Authorization header in 'headers' for this server",
                        self.server
                    )
                }
            }
            Failure::Status(code, body) if body.trim().is_empty() => {
                anyhow!("MCP server '{}' returned HTTP {code} for '{method}'", self.server)
            }
            Failure::Status(code, body) => {
                anyhow!("MCP server '{}' returned HTTP {code} for '{method}': {}", self.server, self.clean.server_text(&body))
            }
        }
    }

    /// 連線或送出失敗。`sent` 為 true 表示請求已送出、回應中斷，需要說明結果不明。
    fn send_error(&self, method: &str, err: reqwest::Error, sent: bool) -> anyhow::Error {
        let reason = match mcp_redirect_refused(&err) {
            Some(refused) => refused.to_string(),
            None => describe_error(&err.without_url()),
        };
        let mut msg = format!("MCP server '{}' request '{method}' failed: {}", self.server, self.clean.clean(&reason));
        if sent {
            msg.push(' ');
            msg.push_str(NOT_SENT_NOTE);
        }
        anyhow!(msg)
    }

    fn no_answer(&self, method: &str) -> anyhow::Error {
        anyhow!("MCP server '{}' never answered '{method}'. {NOT_SENT_NOTE}", self.server)
    }

    fn rpc_error(&self, method: &str, err: &Value) -> anyhow::Error {
        let message = err.get("message").and_then(Value::as_str).unwrap_or("unknown error");
        let code = err.get("code").map(Value::to_string).unwrap_or_else(|| "?".into());
        anyhow!("MCP server '{}' returned an error for '{method}' (code {code}): {}", self.server, self.clean.server_text(message))
    }
}

/// 取出 JSON-RPC 回應的結果或錯誤物件。
fn reply_of(frame: &Value) -> Reply {
    match frame.get("error") {
        Some(err) => Err(err.clone()),
        None => Ok(frame.get("result").cloned().unwrap_or(Value::Null)),
    }
}

/// 最多讀 `cap` 位元組，邊讀邊計算；超過時停止讀取並標記 `truncated`。
struct Captured {
    bytes: Vec<u8>,
    truncated: bool,
}

async fn read_capped(resp: &mut reqwest::Response, cap: usize) -> Result<Captured, reqwest::Error> {
    let mut bytes = Vec::new();
    while let Some(chunk) = resp.chunk().await? {
        let room = cap - bytes.len();
        if chunk.len() > room {
            bytes.extend_from_slice(&chunk[..room]);
            return Ok(Captured { bytes, truncated: true });
        }
        bytes.extend_from_slice(&chunk);
    }
    Ok(Captured { bytes, truncated: false })
}
