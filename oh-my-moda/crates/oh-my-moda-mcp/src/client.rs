use crate::connection::StdioConnection;
use crate::events::McpEventSink;
use crate::http::{push, HttpConnection, ReconnectDelays, SERVER_TIMEOUT_SOURCE};
use crate::retry;
use crate::server_error::{McpServerError, SessionRenewed};
use crate::timeouts::McpTimeouts;
use crate::transport::Transport;
use anyhow::Result;
use oh_my_moda_config::mcp::McpServer;
use serde_json::{json, Value};
use std::collections::HashSet;
use std::sync::{Arc, Mutex};
use std::time::Duration;

/// MCP protocol revision sent in `initialize`.
pub const PROTOCOL_VERSION: &str = "2025-06-18";
/// `clientInfo.name` sent in `initialize`.
pub const CLIENT_NAME: &str = "ommd";
/// MCP 事件擴充的能力識別碼（io.modelcontextprotocol/events）。
pub const EVENTS_EXTENSION: &str = "io.modelcontextprotocol/events";

/// 重送前的檢查，見 [`McpClient::call_tool_checked`]。
pub type ResendCheck<'a> = dyn Fn(Option<&[Value]>) -> Result<()> + Send + Sync + 'a;

/// A connected (handshaken) MCP server.
pub struct McpClient {
    name: String,
    conn: Transport,
    timeouts: McpTimeouts,
    /// 伺服器設定的 `timeout`，只套用於 `tools/call`（FR-319-09）。
    tool_timeout: Option<Duration>,
    initialize_result: Value,
    /// Event subscriptions enabled for this session (SA-267).
    events: bool,
    /// Resource URIs already sent in `resources/subscribe`.
    subscribed: Mutex<HashSet<String>>,
}

impl McpClient {
    /// Connect over the server's transport (stdio spawn or HTTP) and run the
    /// `initialize` → `notifications/initialized` handshake, bounded by
    /// `timeouts.startup`. With an event `sink`, the server's notifications
    /// are delivered to it (SA-267); without one they are dropped.
    pub async fn connect(
        name: &str,
        server: &McpServer,
        timeouts: McpTimeouts,
        sink: Option<McpEventSink>,
    ) -> Result<Self> {
        // 健康檢查等單次連線不重試（FR-319-19）；重試由 pool 呼叫 `attempt` 處理。
        Self::attempt(name, server, timeouts, sink).await.map_err(retry::strip)
    }

    /// 同 [`Self::connect`]，但暫時性失敗保留可重試標記（給 pool 的重試迴圈用）。
    pub(crate) async fn attempt(
        name: &str,
        server: &McpServer,
        timeouts: McpTimeouts,
        sink: Option<McpEventSink>,
    ) -> Result<Self> {
        let events = sink.is_some();
        let (conn, initialize_result) = Transport::connect(name, server, timeouts, sink).await?;
        let tool_timeout = server.tool_timeout();
        Ok(Self {
            name: name.to_string(),
            conn,
            timeouts,
            tool_timeout,
            initialize_result,
            events,
            subscribed: Mutex::default(),
        })
    }

    /// Server name as listed in `--mcp-config`.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// The server's `initialize` result (protocolVersion, capabilities, serverInfo).
    pub fn initialize_result(&self) -> &Value {
        &self.initialize_result
    }

    /// How to use the server, from its `initialize` result. Untrusted text.
    pub fn instructions(&self) -> Option<&str> {
        self.initialize_result["instructions"].as_str()
    }

    /// Whether the server process has exited.
    pub fn is_closed(&self) -> bool {
        self.conn.is_closed()
    }

    /// Whether the server announced `notifications/tools/list_changed` since
    /// the last call; clears the flag.
    pub fn take_tools_changed(&self) -> bool {
        self.conn.take_tools_changed()
    }

    pub fn take_prompts_changed(&self) -> bool {
        self.conn.take_prompts_changed()
    }

    /// 啟動推送串流背景工作（HTTP 連線成功後由 pool.client 呼叫）。
    /// stdio 與 WebSocket 連線不做任何事。`McpClient::connect`（健康檢查）不開 GET。
    /// `delays` 是會話中斷線後各次重連前的等待（FR-319-23）。
    pub(crate) fn start_background(&self, delays: ReconnectDelays) {
        if let Transport::Http(conn) = &self.conn {
            conn.watch_link(delays);
            push::start(conn);
        }
    }

    pub(crate) fn timeouts(&self) -> McpTimeouts {
        self.timeouts
    }

    /// `tools/call` result (`{"content": [...], "isError": bool}`). In an error
    /// result, expanded configuration values are replaced by their `${VAR}`.
    pub async fn call_tool(&self, tool: &str, arguments: Value) -> Result<Value> {
        self.call_tool_checked(tool, arguments, &|_| Ok(())).await
    }

    /// Like [`Self::call_tool`]. `before_resend` runs before the call is sent again (or
    /// first sent on a renewed session) with the tools listed just now, `None` when
    /// listing failed; an error stops the call from being sent.
    pub async fn call_tool_checked(&self, tool: &str, arguments: Value, before_resend: &ResendCheck<'_>) -> Result<Value> {
        let arguments = if arguments.is_null() { json!({}) } else { arguments };
        let params = json!({"name": tool, "arguments": arguments});
        let (mut renewed, mut mismatched) = (false, false);
        // 兩種重送各至多一次。
        let mut result = loop {
            match self.send_tool_call(params.clone(), renewed).await {
                Err(error) if error.is::<SessionRenewed>() => {
                    renewed = true;
                    before_resend(self.list_tools().await.ok().as_deref())?;
                }
                // 工具的標頭標註已改變，伺服器沒有執行這次呼叫：重新列出工具後再送一次。
                Err(error) if !mismatched && self.conn.is_modern() && is_header_mismatch(&error) => {
                    mismatched = true;
                    let Ok(tools) = self.list_tools().await else { return Err(error) };
                    before_resend(Some(&tools))?;
                }
                other => break other?,
            }
        };
        if result["isError"].as_bool() == Some(true) {
            self.conn.redact_value(&mut result);
        }
        Ok(result)
    }

    /// 伺服器設定的 `timeout` 優先於 MCP_TOOL_TIMEOUT（FR-319-09）。
    async fn send_tool_call(&self, params: Value, renewed: bool) -> Result<Value> {
        let (limit, limit_var) = match self.tool_timeout {
            Some(limit) => (limit, SERVER_TIMEOUT_SOURCE),
            None => (self.timeouts.request, "MCP_TOOL_TIMEOUT"),
        };
        self.conn.tool_call(params, limit, limit_var, renewed).await.map_err(retry::strip)
    }

    /// `resources/read` result (`{"contents": [...]}`). With event
    /// subscriptions enabled and a server that declares
    /// `capabilities.resources.subscribe`, the URI is also subscribed once so
    /// later `notifications/resources/updated` arrive (best effort).
    pub async fn read_resource(&self, uri: &str) -> Result<Value> {
        let result = self.request("resources/read", json!({"uri": uri})).await?;
        if self.events && self.supports_subscribe() && self.subscribed.lock().unwrap().insert(uri.to_string()) {
            let _ = self.subscribe_resource(uri).await;
        }
        Ok(result)
    }

    /// Send `resources/subscribe` for `uri`.
    pub async fn subscribe_resource(&self, uri: &str) -> Result<Value> {
        self.request("resources/subscribe", json!({"uri": uri})).await
    }

    /// Whether the server declared `capabilities.resources.subscribe: true`.
    /// 新版連線不送 `resources/subscribe`，視為沒有訂閱。
    pub fn supports_subscribe(&self) -> bool {
        if self.conn.is_modern() {
            return false;
        }
        self.initialize_result["capabilities"]["resources"]["subscribe"].as_bool() == Some(true)
    }

    /// Whether the server offers MCP events: a modern (2026-07-28) connection
    /// whose `capabilities.extensions["io.modelcontextprotocol/events"]` is an
    /// object (an empty object also counts). Old connections never offer events.
    pub fn offers_events(&self) -> bool {
        self.conn.is_modern()
            && self.initialize_result["capabilities"]["extensions"][EVENTS_EXTENSION].is_object()
    }

    /// Whether the server declared `capabilities.prompts` (FR-314-06).
    pub fn offers_prompts(&self) -> bool {
        self.initialize_result["capabilities"]["prompts"].is_object()
    }

    /// `prompts/get` for one prompt of this server. The 60-second request timeout
    /// applies (not `MCP_TOOL_TIMEOUT`); the caller may wrap it in its own deadline.
    pub async fn get_prompt(&self, name: &str, arguments: Value) -> Result<Value> {
        let params = json!({"name": name, "arguments": arguments});
        self.request_within("prompts/get", params, self.timeouts().request, "MCP_TOOL_TIMEOUT").await.map_err(retry::strip)
    }

    /// 訂閱串流用：stdio 連線的 `Arc`（HTTP 連線時為 None）。
    pub(crate) fn stdio_connection(&self) -> Option<Arc<StdioConnection>> {
        match &self.conn {
            Transport::Stdio(conn) => Some(conn.clone()),
            Transport::Http(_) | Transport::Ws(_) => None,
        }
    }

    /// 訂閱串流用：HTTP 連線的 `Arc`（stdio 連線時為 None）。
    pub(crate) fn http_connection(&self) -> Option<Arc<HttpConnection>> {
        match &self.conn {
            Transport::Http(conn) => Some(conn.clone()),
            Transport::Stdio(_) | Transport::Ws(_) => None,
        }
    }

    /// Close the server's stdin, wait the grace period, kill it if still
    /// running, and reap it. Later requests report the server as not running.
    pub async fn shutdown(&self) {
        self.conn.shutdown().await
    }

    async fn request(&self, method: &str, params: Value) -> Result<Value> {
        self.request_within(method, params, self.timeouts.request, "MCP_TOOL_TIMEOUT").await
    }

    /// Like `request` with an explicit limit and the variable overriding it.
    pub(crate) async fn request_within(
        &self,
        method: &str,
        params: Value,
        limit: std::time::Duration,
        limit_var: &str,
    ) -> Result<Value> {
        self.request_within_raw(method, params, limit, limit_var).await.map_err(retry::strip)
    }

    /// 同 `request_within`，但保留可重試標記（探索重試用，見 `paging.rs`）。
    pub(crate) async fn request_within_raw(
        &self,
        method: &str,
        params: Value,
        limit: std::time::Duration,
        limit_var: &str,
    ) -> Result<Value> {
        self.conn.request(method, params, limit, limit_var).await
    }

    /// 送出請求並回傳伺服器層級的結果（供訂閱使用）。
    pub(crate) async fn request_reply_raw(
        &self,
        method: &str,
        params: Value,
        timeout: Duration,
        timeout_var: &str,
    ) -> Result<Result<Value, crate::transport::ReplyError>> {
        self.conn.request_reply(method, params, timeout, timeout_var).await
    }
}

/// 伺服器回 `HeaderMismatch`（`-32020`）；規格規定以 HTTP 400 回覆，兩種形式都接受。
fn is_header_mismatch(error: &anyhow::Error) -> bool {
    matches!(
        error.downcast_ref::<McpServerError>(),
        Some(McpServerError::RpcError { code: Some(-32020), .. } | McpServerError::HttpStatus { code: Some(-32020), .. })
    )
}
