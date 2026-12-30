//! Streamable HTTP 傳輸（REQ-319 第一批，FR-319-01～07、10～12、14）。
//! 每則 JSON-RPC 訊息一個 POST；回應可為 JSON 或 SSE。回應串流中斷時以 GET 接續（`resume.rs`）。

mod cancel;
mod era;
mod error;
mod headers;
mod idle;
mod mirror;
pub(crate) mod push;
mod reconnect;
mod response;
mod resume;
mod session;
mod sse;

use crate::era::EraTable;
use crate::events::McpEventSink;
use crate::modern::{check_result_type, with_meta};
use crate::reader::{Notifications, Reply};
use crate::retry::{self, Cause};
use crate::server_error::McpServerError;
use crate::timeouts::McpTimeouts;
use anyhow::{anyhow, bail, Result};
use cancel::Cancel;
use error::{truncate, with_outcome, Sanitizer, SHOWN_CHARS};
use idle::{within_idle, Stall};
use oh_my_moda_config::debug::log;
use oh_my_moda_config::mcp::McpServer;
use oh_my_moda_config::mcp_expand::without_defaults;
use oh_my_moda_model::tls::{describe_error, mcp_client_builder, mcp_redirect_refused};
use reqwest::header::{HeaderMap, HeaderName, HeaderValue, ACCEPT, CONTENT_TYPE, RETRY_AFTER};
use reqwest::Url;
use reconnect::Link;
pub(crate) use reconnect::{ReconnectDelays, RECONNECT_DELAYS};
use response::read_capped;
use serde_json::{json, Value};
use session::Session;
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex as StdMutex};
use std::time::Duration;
use tokio::sync::{Mutex, Notify};

/// 單一 JSON 回應與單一 SSE 事件的上限（FR-319-11）。
const MAX_RESPONSE_BYTES: usize = 16 * 1024 * 1024;
/// 錯誤回應本體最多讀取的位元組數（FR-319-11）。
const MAX_ERROR_BODY_BYTES: usize = 64 * 1024;
const ACCEPT_VALUE: &str = "application/json, text/event-stream";
/// 工具呼叫的逾時來源是伺服器設定時的說明（見 `client.rs`）。
pub(crate) const SERVER_TIMEOUT_SOURCE: &str = "the server's 'timeout' setting";

/// 一次 POST 的失敗：HTTP 狀態碼（與本體）、閒置上限到時，或已說明好的錯誤。
enum Failure {
    /// HTTP 狀態碼、本體，以及 429 的 Retry-After（FR-319-19）。
    Status(u16, String, Option<Duration>),
    /// 超過閒置上限（或伺服器 `timeout`）仍沒有回應或進度。
    Idle(Duration),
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
    /// 閒置上限（FR-319-09）；伺服器 `timeout` 較長時改用它。`None` 為停用。
    idle: Option<Duration>,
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
    /// 推送串流背景工作的中斷控制（shutdown / Drop 會中止）。
    push_abort: StdMutex<Option<tokio::task::AbortHandle>>,
    /// 單次 `initialize` 的上限（MCP_TIMEOUT）；重連時使用。
    startup: Duration,
    /// 會話中的連線狀態與重連工作（FR-319-23）。
    link: Link,
    /// [`EraTable`] 的鍵。
    era_key: (String, String),
    /// 新版連線：工具名 → 合格的 `(Mcp-Param-<名稱>, 屬性路徑)` 清單（來自 `tools/list` 的 `inputSchema`）。
    tool_headers: StdMutex<HashMap<String, Vec<(String, Vec<String>)>>>,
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
        let clean = Sanitizer::new(
            expanded.redactor().clone(),
            expanded.headers().iter().map(|(k, v)| (k.as_str(), v.as_str())),
        );
        let url = expanded.url().unwrap_or_default().to_string();
        match Url::parse(&url) {
            Ok(parsed) if matches!(parsed.scheme(), "http" | "https") => {}
            _ => {
                let shown = clean.clean(&without_defaults(config.entry().url.as_deref().unwrap_or_default()));
                bail!("MCP server '{name}' has url '{shown}', which is not an http or https address; it was not contacted")
            }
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
            // 伺服器 `timeout` 比閒置上限長時，閒置上限改用它（FR-319-09）。
            idle: timeouts.idle.map(|idle| match config.tool_timeout() {
                Some(limit) if limit > idle => limit,
                _ => idle,
            }),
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
            clean,
            push_abort: StdMutex::new(None),
            startup: timeouts.startup,
            link: Link::default(),
            era_key: EraTable::key(name, config),
            tool_headers: StdMutex::new(HashMap::new()),
        };
        let init = match tokio::time::timeout(timeouts.startup, conn.handshake()).await {
            Ok(result) => result?,
            // 每次嘗試各自受 MCP_TIMEOUT 限制；逾時可重試（FR-319-19）。
            Err(_) => {
                let msg = format!(
                    "MCP server '{}' timed out after {} ms waiting for 'initialize' (override with MCP_TIMEOUT in milliseconds)",
                    name,
                    timeouts.startup.as_millis()
                );
                return Err(retry::transient(anyhow!(msg), Cause::Timeout, None));
            }
        };
        Ok((conn, init))
    }

    pub(crate) fn is_closed(&self) -> bool {
        self.closed.load(Ordering::SeqCst)
    }

    /// 伺服器使用 MCP 2026-07-28。
    pub(crate) fn is_modern(&self) -> bool {
        self.session.lock().unwrap().modern
    }

    pub(crate) fn take_tools_changed(&self) -> bool {
        self.notifications.tools_changed.swap(false, Ordering::SeqCst)
    }

    /// 遮蔽字串中的展開值、標頭值與 session id（不含控制字元處理）。
    pub(crate) fn redact_value(&self, value: &mut Value) {
        match value {
            Value::String(s) => *s = self.clean.redact(s),
            Value::Array(items) => items.iter_mut().for_each(|v| self.redact_value(v)),
            Value::Object(map) => map.values_mut().for_each(|v| self.redact_value(v)),
            _ => {}
        }
    }

    /// 標記關閉並喚醒進行中的請求，並中止推送串流背景工作。不送 DELETE，不等待（NFR-319-04）。
    pub(crate) async fn shutdown(&self) {
        self.closed.store(true, Ordering::SeqCst);
        self.stop.notify_waiters();
        if let Some(handle) = self.push_abort.lock().unwrap().take() {
            handle.abort();
        }
        self.link.abort();
    }

    /// 送出請求並等待同 `id` 的回應，整體受 `timeout` 限制。
    ///
    /// `tools/call` 收到 `-32020`（HeaderMismatch）時，重新取得 `tools/list`
    /// 後再送一次，只重試一次；其他錯誤不重試。
    pub(crate) async fn request(&self, method: &str, params: Value, timeout: Duration, timeout_var: &str) -> Result<Value> {
        if self.is_closed() {
            bail!("MCP server '{}' is not running (it was shut down); cannot send '{}'", self.server, method);
        }
        let result = self.send_request_once(method, params, timeout, timeout_var).await?;
        if self.is_modern() {
            check_result_type(&self.server, method, &result)?;
        }
        if method == "tools/list" {
            self.refresh_tool_headers(&result);
        }
        Ok(result)
    }

    /// 單次送出（不對外公開）。`-32020` 時重新取得 `tools/list` 後再送一次，只重試一次；
    /// 不經 [`Self::request`]，避免 async 遞迴。
    async fn send_request_once(
        &self,
        method: &str,
        params: Value,
        timeout: Duration,
        timeout_var: &str,
    ) -> Result<Value> {
        let mut retried = false;
        loop {
            let id = self.next_id.fetch_add(1, Ordering::SeqCst);
            // `tools/list` 與 `initialize` 不套用閒置上限（FR-319-09）。
            let idle = if method == "tools/list" { None } else { self.idle };
            // 參數標頭（Mcp-Method、Mcp-Name、Mcp-Param-*）。
            let extra = self.request_headers(method, &params);
            // 逾時、閒置或本 future 被丟棄時送取消（FR-319-09）；結束時已有結果則解除。
            let mut cancel = Cancel::new(self, id);
            let stopped = self.stop.notified();
            let outcome = tokio::select! {
                r = tokio::time::timeout(timeout, self.send_with_session(method, id, &params, idle, &extra)) => r,
                _ = stopped => {
                    // shutdown 造成的中止不送取消（NFR-319-04）。
                    cancel.disarm();
                    bail!("MCP server '{}' was shut down while '{}' was in progress", self.server, method)
                }
            };
            match outcome {
                Err(_elapsed) => {
                    cancel.set_reason("timeout");
                    bail!(with_outcome(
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
                Ok(Ok(Ok(result))) => {
                    cancel.disarm();
                    return Ok(result);
                }
                Ok(Ok(Err(rpc_error))) => {
                    cancel.disarm();
                    let code = rpc_error.get("code").and_then(Value::as_i64);
                    // `-32020` HeaderMismatch：重新取得 `tools/list` 後再送一次，只重試一次。
                    if code == Some(-32020) && method == "tools/call" && !retried {
                        retried = true;
                        self.refresh_tools_list(timeout, timeout_var).await;
                        continue;
                    }
                    return Err(self.rpc_error(method, &rpc_error));
                }
                Ok(Err(failure @ Failure::Idle(_))) => {
                    cancel.set_reason("idle timeout");
                    return Err(self.failure(method, failure));
                }
                Ok(Err(failure)) => {
                    cancel.disarm();
                    return Err(self.failure(method, failure));
                }
            }
        }
    }

    /// 重新取得 `tools/list` 並重建 `tool_headers`（`-32020` 重試用；不檢查版本類型，也不對外公開）。
    async fn refresh_tools_list(&self, timeout: Duration, _timeout_var: &str) {
        let id = self.next_id.fetch_add(1, Ordering::SeqCst);
        let extra = self.request_headers("tools/list", &json!({}));
        if let Ok(Ok(reply)) = self.send_with_session("tools/list", id, &json!({}), None, &extra).await {
            self.refresh_tool_headers(&reply);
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
    async fn send_with_session(
        &self,
        method: &str,
        id: u64,
        params: &Value,
        idle: Option<Duration>,
        extra: &[(String, HeaderValue)],
    ) -> Result<Reply, Failure> {
        // 重連已放棄：先恢復連線才送出（這次呼叫還沒有送出過，不違反 FR-319-10）。
        self.restore_if_failed().await.map_err(Failure::Other)?;
        let session = self.snapshot();
        let seen = session.generation;
        // 本文依當時的 session 組成：重新初始化後可能換成另一個協定版本。
        let body = |session: &Session| {
            let params = if session.modern { with_meta(params.clone()) } else { params.clone() };
            json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params})
        };
        match self.exchange(method, id, &body(&session), &session, idle, extra).await {
            Err(Failure::Status(404, ..)) if session.id.is_some() => {
                self.reinitialize(seen).await.map_err(Failure::Other)?;
                let session = self.snapshot();
                match self.exchange(method, id, &body(&session), &session, idle, extra).await {
                    Err(Failure::Status(404, ..)) => {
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
        self.handshake().await?;
        self.link_restored();
        Ok(())
    }

    fn snapshot(&self) -> Session {
        self.session.lock().unwrap().clone()
    }

    /// 依 `tools/list` 的結果重建 `tool_headers`：每個工具的 `inputSchema` 經
    /// Schema Extension 驗證，合格的以工具名為鍵儲存，不合格的移除並寫 debug log。
    fn refresh_tool_headers(&self, result: &Value) {
        let mut map = HashMap::new();
        if let Some(tools) = result.get("tools").and_then(Value::as_array) {
            for tool in tools {
                let name = match tool.get("name").and_then(Value::as_str) {
                    Some(n) => n.to_string(),
                    None => continue,
                };
                let schema = tool.get("inputSchema").unwrap_or(&Value::Null);
                match mirror::param_headers(schema) {
                    Ok(specs) if !specs.is_empty() => {
                        map.insert(name, specs);
                    }
                    Ok(_) => {}
                    Err(reason) => {
                        log(
                            "mcp",
                            format!(
                                "MCP server '{}': dropping tool '{}' from tools/list: {reason}",
                                self.server, name
                            ),
                        );
                    }
                }
            }
        }
        *self.tool_headers.lock().unwrap() = map;
    }

    /// POST 一則請求，讀取回應（JSON 或 SSE）直到同 `id` 的回應到達。
    async fn exchange(
        &self,
        method: &str,
        id: u64,
        body: &Value,
        session: &Session,
        idle: Option<Duration>,
        extra: &[(String, HeaderValue)],
    ) -> Result<(Reply, Option<String>), Failure> {
        // 等待回應標頭也受閒置上限限制（FR-319-09：不另設 60 秒標頭上限）。
        let mut resp = within_idle(idle, self.post(body, session, extra).send()).await.map_err(|s| self.stall(method, s))?;
        let new_session = resp.headers().get("mcp-session-id").and_then(|v| v.to_str().ok()).map(str::to_string);
        let status = resp.status();
        if !status.is_success() {
            let retry_after = retry_after_header(&resp, status.as_u16());
            let body = read_capped(&mut resp, MAX_ERROR_BODY_BYTES, idle).await.map(|c| String::from_utf8_lossy(&c.bytes).into_owned());
            return Err(Failure::Status(status.as_u16(), body.unwrap_or_default(), retry_after));
        }
        let content_type = resp.headers().get(CONTENT_TYPE).and_then(|v| v.to_str().ok()).unwrap_or_default();
        let reply = match headers::media_type(content_type).as_str() {
            "application/json" => self.read_json(&mut resp, method, id, session, idle).await?,
            "text/event-stream" => self.read_sse(&mut resp, method, id, session, idle).await?,
            other => {
                let shown = self.clean.clean(other);
                return Err(Failure::Other(anyhow!("MCP server '{}': Unexpected content type: {shown}", self.server)));
            }
        };
        Ok((reply, new_session))
    }

    /// 送出不需要回應內容的 POST（通知）；任何 2xx 都算成功。
    async fn send_plain(&self, method: &str, body: &Value, session: &Session) -> Result<(), Failure> {
        let mut resp = self.post(body, session, &[]).send().await.map_err(|e| Failure::Other(self.send_error(method, e)))?;
        let status = resp.status();
        if status.is_success() {
            return Ok(());
        }
        let text = read_capped(&mut resp, MAX_ERROR_BODY_BYTES, None).await.map(|c| String::from_utf8_lossy(&c.bytes).into_owned());
        Err(Failure::Status(status.as_u16(), text.unwrap_or_default(), None))
    }

    /// 每個請求共用的標頭：設定的 `headers`、`Accept`、協定版本、session。
    fn with_headers(&self, req: reqwest::RequestBuilder, accept: &str, session: &Session) -> reqwest::RequestBuilder {
        let mut req = req.headers(self.headers.clone()).header(ACCEPT, accept);
        if let Some(version) = &session.version {
            req = req.header("MCP-Protocol-Version", version.as_str());
        }
        if let Some(id) = &session.id {
            req = req.header("Mcp-Session-Id", id.as_str());
        }
        req
    }

    /// 組裝 Mcp-Method、Mcp-Name 與 Mcp-Param-* 標頭（新版連線的 `tools/call` 會加上參數標頭）。
    fn request_headers(&self, method: &str, params: &Value) -> Vec<(String, HeaderValue)> {
        let mut headers = mirror::standard(&json!({"method": method, "params": params}));
        if method == "tools/call" {
            let session = self.snapshot();
            if session.modern {
                if let Some(name) = params.get("name").and_then(Value::as_str) {
                    if let Some(specs) = self.tool_headers.lock().unwrap().get(name) {
                        if let Some(arguments) = params.get("arguments") {
                            for (header_name, path) in specs {
                                if let Some(value) = Self::path_get(arguments, path) {
                                    if let Some(encoded) = Self::encode_param(value) {
                                        headers.push((format!("Mcp-Param-{header_name}"), encoded));
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
        headers
    }

    /// 沿 `properties` 鍵鏈取值；中途缺欄位回 None。
    fn path_get<'a>(value: &'a Value, path: &[String]) -> Option<&'a Value> {
        let mut cur = value;
        for key in path {
            cur = cur.get(key)?;
        }
        Some(cur)
    }

    /// 依規格編碼參數值：字串照原文、整數十進位、布林 `true`/`false`；
    /// `null`、型別不符、或整數超出 JavaScript safe range 時不加標頭。
    fn encode_param(value: &Value) -> Option<HeaderValue> {
        match value {
            Value::String(s) => Some(mirror::encode(s)),
            Value::Number(n) => {
                if let Some(i) = n.as_i64() {
                    (-9007199254740991..=9007199254740991).contains(&i).then(|| {
                        HeaderValue::from_str(&i.to_string()).expect("i64 header value is valid")
                    })
                } else if let Some(u) = n.as_u64() {
                    (u <= 9007199254740991).then(|| {
                        HeaderValue::from_str(&u.to_string()).expect("u64 header value is valid")
                    })
                } else {
                    None
                }
            }
            Value::Bool(b) => {
                HeaderValue::from_str(if *b { "true" } else { "false" }).ok()
            }
            _ => None,
        }
    }

    fn post(&self, body: &Value, session: &Session, extra: &[(String, HeaderValue)]) -> reqwest::RequestBuilder {
        let mut req = self.with_headers(self.client.post(self.url.as_str()), ACCEPT_VALUE, session);
        for (name, value) in extra {
            req = req.header(name.as_str(), value.clone());
        }
        req.json(body)
    }

    /// 等待失敗轉為 [`Failure`]：閒置上限到時另成一類，其餘為連線或送出錯誤。
    fn stall(&self, method: &str, stall: Stall) -> Failure {
        match stall {
            Stall::Idle(limit) => Failure::Idle(limit),
            Stall::Http(err) => Failure::Other(self.send_error(method, err)),
        }
    }

    fn failure(&self, method: &str, failure: Failure) -> anyhow::Error {
        match failure {
            Failure::Other(err) => err,
            Failure::Idle(limit) => anyhow!(with_outcome(
                format!(
                    "MCP server '{}' sent no response or progress for {} ms while waiting for '{method}' (set CLAUDE_CODE_MCP_TOOL_IDLE_TIMEOUT to change the limit; 0 turns it off)",
                    self.server,
                    limit.as_millis()
                ),
                method
            )),
            // 401、403 的本體若是 JSON-RPC `error`，保留 code 與 message（D-315：與 4xx 相同處理）。
            Failure::Status(code @ (401 | 403), body, _) => {
                let (code_rpc, message) = self.rpc_fields(&body);
                anyhow::Error::new(McpServerError::Unauthorized {
                    server: self.server.clone(),
                    status: code,
                    configured_auth: self.configured_auth,
                    code: code_rpc,
                    message,
                })
            }
            // 4xx：伺服器拒絕了請求，不加「結果不明」（否則模型會誤以為工具可能已執行）。
            // 5xx：伺服器可能已處理後才失敗，加上說明。
            Failure::Status(code, body, retry_after) => {
                let shown = if body.trim().is_empty() {
                    String::new()
                } else {
                    format!(": {}", self.clean.server_text(&body))
                };
                let msg = format!("MCP server '{}' returned HTTP {code} for '{method}'{shown}", self.server);
                let text = if code >= 500 { with_outcome(msg, method) } else { msg };
                let (code_rpc, message) = self.rpc_fields(&body);
                let error = anyhow::Error::new(McpServerError::HttpStatus { status: code, code: code_rpc, message, text });
                // 5xx 與 429 可重試（FR-319-19、FR-319-20）；429 依 Retry-After。
                match code {
                    429 => retry::transient(error, Cause::RateLimited, retry_after),
                    500..=599 => retry::transient(error, Cause::Server, None),
                    _ => error,
                }
            }
        }
    }

    /// 連線或送出失敗。連線被拒、建構錯誤與重新導向被拒確定沒有送出（不加結果不明說明）；
    /// 其他錯誤在請求送出後發生，對 `tools/call` 加上說明（[`with_outcome`]）。
    fn send_error(&self, method: &str, err: reqwest::Error) -> anyhow::Error {
        let refused = mcp_redirect_refused(&err);
        let connect = err.is_connect();
        let not_sent = connect || err.is_builder() || refused.is_some();
        let reason = match &refused {
            Some(refused) => refused.to_string(),
            None => describe_error(&err.without_url()),
        };
        let msg = format!("MCP server '{}' request '{method}' failed: {}", self.server, self.clean.clean(&reason));
        // 連線被拒可重試；重新導向被拒與建構錯誤不重試。送出後中斷（FR-319-20 的探索重試用）標為 Disconnect。
        if connect && refused.is_none() {
            self.connection_refused();
            return retry::transient(anyhow!(msg), Cause::Connect, None);
        }
        if not_sent {
            return anyhow!(msg);
        }
        retry::transient(anyhow!(with_outcome(msg, method)), Cause::Disconnect, None)
    }

    fn no_answer(&self, method: &str) -> anyhow::Error {
        // 回應結束前連線就關閉：與送出後中斷相同（只有探索重試會重送）。
        let msg = with_outcome(format!("MCP server '{}' never answered '{method}'.", self.server), method);
        retry::transient(anyhow!(msg), Cause::Disconnect, None)
    }

    /// [`Self::http_rpc_error`] 的兩欄形式；本體不是 JSON-RPC `error` 時兩者皆為 None。
    fn rpc_fields(&self, body: &str) -> (Option<i64>, Option<String>) {
        match self.http_rpc_error(body) {
            Some((c, m)) => (Some(c), Some(m)),
            None => (None, None),
        }
    }

    /// 非 2xx 本體是 JSON-RPC `error` 時取出 `code` 與遮蔽、截斷後的 `message`。
    fn http_rpc_error(&self, body: &str) -> Option<(i64, String)> {
        let value: Value = serde_json::from_str(body.trim()).ok()?;
        if value.get("jsonrpc")?.as_str()? != "2.0" {
            return None;
        }
        let error = value.get("error")?;
        let code = error.get("code")?.as_i64()?;
        let message = error.get("message")?.as_str()?;
        Some((code, truncate(&self.clean.clean(message), SHOWN_CHARS)))
    }

    fn rpc_error(&self, method: &str, err: &Value) -> anyhow::Error {
        let message = err.get("message").and_then(Value::as_str).unwrap_or("unknown error");
        anyhow::Error::new(McpServerError::RpcError {
            server: self.server.clone(),
            method: method.to_string(),
            code: err.get("code").and_then(Value::as_i64),
            // 與舊的顯示相同：遮蔽、移除控制字元、截斷（伺服器提供的文字）。
            message: truncate(&self.clean.clean(message), SHOWN_CHARS),
        })
    }
}

impl Drop for HttpConnection {
    fn drop(&mut self) {
        if let Some(handle) = self.push_abort.lock().unwrap().take() {
            handle.abort();
        }
        self.link.abort();
    }
}

/// 429 的 `Retry-After`（秒數或 HTTP 日期），上限由 [`retry::transient`] 套用。
fn retry_after_header(resp: &reqwest::Response, status: u16) -> Option<Duration> {
    if status != 429 {
        return None;
    }
    let value = resp.headers().get(RETRY_AFTER)?.to_str().ok()?;
    retry::parse_retry_after(value, chrono::Utc::now())
}
