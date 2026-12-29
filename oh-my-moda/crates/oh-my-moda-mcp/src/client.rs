use crate::events::McpEventSink;
use crate::http::{push, Reconnect, SERVER_TIMEOUT_SOURCE, SessionState};
use crate::retry;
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
    /// 會話連線狀態（HTTP 連線被拒時的背景重連用；stdio 連線不啟用重連）。
    state: Arc<Reconnect>,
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
            state: Arc::new(Reconnect::new()),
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

    /// 會話連線狀態（HTTP 連線被拒時的背景重連用；stdio 連線不啟用重連）。
    pub(crate) fn state(&self) -> Arc<Reconnect> {
        self.state.clone()
    }

    /// 啟動推送串流背景工作（HTTP 連線成功後由 pool.client 呼叫）。
    /// stdio 連線不做任何事。`McpClient::connect`（健康檢查）不開 GET。
    pub(crate) fn start_background(&self) {
        if let Transport::Http(conn) = &self.conn {
            push::start(conn, self.state.clone());
        }
    }

    pub(crate) fn timeouts(&self) -> McpTimeouts {
        self.timeouts
    }

    /// `tools/call` result (`{"content": [...], "isError": bool}`). In an error
    /// result, expanded configuration values are replaced by their `${VAR}`.
    pub async fn call_tool(&self, tool: &str, arguments: Value) -> Result<Value> {
        let arguments = if arguments.is_null() { json!({}) } else { arguments };
        let params = json!({"name": tool, "arguments": arguments});
        // 伺服器設定的 `timeout` 優先於 MCP_TOOL_TIMEOUT（FR-319-09）。
        let mut result = match self.tool_timeout {
            Some(limit) => self.request_within("tools/call", params, limit, SERVER_TIMEOUT_SOURCE).await?,
            None => self.request("tools/call", params).await?,
        };
        if result["isError"].as_bool() == Some(true) {
            self.conn.redact_value(&mut result);
        }
        Ok(result)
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
    pub fn supports_subscribe(&self) -> bool {
        self.initialize_result["capabilities"]["resources"]["subscribe"].as_bool() == Some(true)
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
        // Failed 狀態下的下一次呼叫：先 handshake，成功才送出這次呼叫；失敗則維持 Failed。
        if self.state.state().await == SessionState::Failed {
            if let Transport::Http(conn) = &self.conn {
                match conn.handshake().await {
                    Ok(_) => {
                        self.state.set_connected().await;
                        conn.set_tools_changed();
                    }
                    Err(e) => return Err(e),
                }
            }
        }
        self.conn.request(method, params, limit, limit_var).await
    }
}
