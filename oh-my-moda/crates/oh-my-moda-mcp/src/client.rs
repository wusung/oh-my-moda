use crate::connection::StdioConnection;
use crate::events::McpEventSink;
use crate::timeouts::McpTimeouts;
use anyhow::{bail, Result};
use oh_my_moda_config::mcp::McpServer;
use oh_my_moda_config::mcp_expand::without_defaults;
use oh_my_moda_config::mcp_transport::McpTransport;
use serde_json::{json, Value};
use std::collections::HashSet;
use std::sync::Mutex;

/// MCP protocol revision sent in `initialize`.
pub const PROTOCOL_VERSION: &str = "2025-06-18";
/// `clientInfo.name` sent in `initialize`.
pub const CLIENT_NAME: &str = "ommd";

/// A connected (handshaken) MCP server.
pub struct McpClient {
    name: String,
    conn: StdioConnection,
    timeouts: McpTimeouts,
    initialize_result: Value,
    /// Event subscriptions enabled for this session (SA-267).
    events: bool,
    /// Resource URIs already sent in `resources/subscribe`.
    subscribed: Mutex<HashSet<String>>,
}

impl McpClient {
    /// Spawn the server and run the `initialize` → `notifications/initialized`
    /// handshake, bounded by `timeouts.startup`. With an event `sink`, the
    /// server's notifications are delivered to it (SA-267); without one they
    /// are dropped.
    pub async fn connect(
        name: &str,
        server: &McpServer,
        timeouts: McpTimeouts,
        sink: Option<McpEventSink>,
    ) -> Result<Self> {
        match server.expanded().transport() {
            McpTransport::Stdio => {}
            McpTransport::Http | McpTransport::Sse => bail!(
                "MCP server '{}' is configured with url '{}': HTTP MCP transport not yet supported (only stdio 'command' servers work in this build)",
                name,
                without_defaults(server.entry().url.as_deref().unwrap_or_default())
            ),
            kind @ McpTransport::Unsupported(_) => {
                bail!("MCP server '{name}' has unsupported type '{kind}' (expected stdio, http or sse); it was not started")
            }
        }
        let events = sink.is_some();
        let conn = StdioConnection::spawn(name, server, sink)?;
        let params = json!({
            "protocolVersion": PROTOCOL_VERSION,
            "capabilities": {},
            "clientInfo": {"name": CLIENT_NAME, "version": env!("CARGO_PKG_VERSION")},
        });
        let initialize_result = conn
            .request("initialize", params, timeouts.startup, "MCP_TIMEOUT")
            .await?;
        conn.notify("notifications/initialized", None).await?;
        Ok(Self { name: name.to_string(), conn, timeouts, initialize_result, events, subscribed: Mutex::default() })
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

    pub(crate) fn timeouts(&self) -> McpTimeouts {
        self.timeouts
    }

    /// `tools/call` result (`{"content": [...], "isError": bool}`). In an error
    /// result, expanded configuration values are replaced by their `${VAR}`.
    pub async fn call_tool(&self, tool: &str, arguments: Value) -> Result<Value> {
        let arguments = if arguments.is_null() { json!({}) } else { arguments };
        let mut result = self.request("tools/call", json!({"name": tool, "arguments": arguments})).await?;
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
        self.conn.request(method, params, limit, limit_var).await
    }
}
