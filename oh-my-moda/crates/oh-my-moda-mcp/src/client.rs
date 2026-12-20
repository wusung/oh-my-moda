use crate::connection::StdioConnection;
use crate::timeouts::McpTimeouts;
use anyhow::{bail, Result};
use oh_my_moda_config::mcp::McpServerEntry;
use serde_json::{json, Value};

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
}

impl McpClient {
    /// Spawn the server and run the `initialize` → `notifications/initialized`
    /// handshake, bounded by `timeouts.startup`.
    pub async fn connect(name: &str, entry: &McpServerEntry, timeouts: McpTimeouts) -> Result<Self> {
        if entry.command.is_none() {
            if let Some(url) = &entry.url {
                bail!(
                    "MCP server '{}' is configured with url '{}': HTTP MCP transport not yet supported (only stdio 'command' servers work in this build)",
                    name,
                    url
                );
            }
        }
        let conn = StdioConnection::spawn(name, entry)?;
        let params = json!({
            "protocolVersion": PROTOCOL_VERSION,
            "capabilities": {},
            "clientInfo": {"name": CLIENT_NAME, "version": env!("CARGO_PKG_VERSION")},
        });
        let initialize_result = conn
            .request("initialize", params, timeouts.startup, "MCP_TIMEOUT")
            .await?;
        conn.notify("notifications/initialized", None).await?;
        Ok(Self { name: name.to_string(), conn, timeouts, initialize_result })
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

    /// `tools/call` result (`{"content": [...], "isError": bool}`).
    pub async fn call_tool(&self, tool: &str, arguments: Value) -> Result<Value> {
        let arguments = if arguments.is_null() { json!({}) } else { arguments };
        self.request("tools/call", json!({"name": tool, "arguments": arguments})).await
    }

    /// `resources/read` result (`{"contents": [...]}`).
    pub async fn read_resource(&self, uri: &str) -> Result<Value> {
        self.request("resources/read", json!({"uri": uri})).await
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
