use crate::connection::StdioConnection;
use crate::events::McpEventSink;
use crate::timeouts::McpTimeouts;
use anyhow::{bail, Result};
use oh_my_moda_config::mcp::McpServerEntry;
use serde_json::{json, Value};
use std::collections::HashSet;
use std::sync::Mutex;

/// MCP protocol revision sent in `initialize`.
pub const PROTOCOL_VERSION: &str = "2025-06-18";
/// `clientInfo.name` sent in `initialize`.
pub const CLIENT_NAME: &str = "ommd";

/// Upper bound on `tools/list` pages (guards against a server that keeps
/// returning a `nextCursor`).
const MAX_TOOL_PAGES: usize = 100;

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
        entry: &McpServerEntry,
        timeouts: McpTimeouts,
        sink: Option<McpEventSink>,
    ) -> Result<Self> {
        if entry.command.is_none() {
            if let Some(url) = &entry.url {
                bail!(
                    "MCP server '{}' is configured with url '{}': HTTP MCP transport not yet supported (only stdio 'command' servers work in this build)",
                    name,
                    url
                );
            }
        }
        let events = sink.is_some();
        let conn = StdioConnection::spawn(name, entry, sink)?;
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

    /// Whether the server process has exited.
    pub fn is_closed(&self) -> bool {
        self.conn.is_closed()
    }

    /// `tools/list` result (`{"tools": [...]}`).
    pub async fn list_tools(&self) -> Result<Value> {
        self.request("tools/list", json!({})).await
    }

    /// Every tool from `tools/list`, following `nextCursor` until the last
    /// page (SA-305 FR-287-01). Each page is bounded by the startup timeout
    /// (`MCP_TIMEOUT`): tool discovery is part of connecting the server.
    pub async fn list_all_tools(&self) -> Result<Vec<Value>> {
        let mut tools = Vec::new();
        let mut cursor: Option<String> = None;
        for _ in 0..MAX_TOOL_PAGES {
            let params = match &cursor {
                Some(c) => json!({"cursor": c}),
                None => json!({}),
            };
            let page = self.conn.request("tools/list", params, self.timeouts.startup, "MCP_TIMEOUT").await?;
            if let Some(list) = page.get("tools").and_then(Value::as_array) {
                tools.extend(list.iter().cloned());
            }
            cursor = page.get("nextCursor").and_then(Value::as_str).filter(|c| !c.is_empty()).map(str::to_string);
            if cursor.is_none() {
                return Ok(tools);
            }
        }
        bail!("MCP server '{}' returned more than {} tools/list pages", self.name, MAX_TOOL_PAGES)
    }

    /// Whether the server sent `notifications/tools/list_changed` since the
    /// last call (SA-305 FR-287-11).
    pub fn take_tools_changed(&self) -> bool {
        self.conn.take_tools_changed()
    }

    /// `resources/list` result (`{"resources": [...]}`).
    pub async fn list_resources(&self) -> Result<Value> {
        self.request("resources/list", json!({})).await
    }

    /// `tools/call` result (`{"content": [...], "isError": bool}`).
    pub async fn call_tool(&self, tool: &str, arguments: Value) -> Result<Value> {
        let arguments = if arguments.is_null() { json!({}) } else { arguments };
        self.request("tools/call", json!({"name": tool, "arguments": arguments})).await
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
        self.conn
            .request(method, params, self.timeouts.request, "MCP_TOOL_TIMEOUT")
            .await
    }
}
