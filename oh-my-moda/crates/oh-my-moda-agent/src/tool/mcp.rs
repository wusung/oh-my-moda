use crate::tool::Tool;
use async_trait::async_trait;
use serde_json::{json, Value};
use std::any::Any;
use std::sync::Arc;
use oh_my_moda_config::debug;
use oh_my_moda_config::settings::Settings;
use oh_my_moda_config::mcp::{McpConfig, McpServerEntry};
use oh_my_moda_mcp::{McpClientPool, McpTimeouts};
use anyhow::{anyhow, Error, Result};

/// A tool for interacting with MCP (Model Context Protocol) servers.
///
/// This tool is the enforcement point for `--strict-mcp-config` (REQ-052):
/// every operation resolves the target server through [`McpTool::check_server`],
/// which only admits servers explicitly listed in `--mcp-config`.
///
/// - Standard mode (`strict == false`): only servers present in the loaded
///   `--mcp-config` are reachable (this build has no other MCP source).
/// - Strict mode (`strict == true`): identical allow-list, but any attempt to
///   use a server outside `--mcp-config` is rejected with an explicit
///   `strict-mcp-config` error message (FR-052-03 / FR-052-04).
///
/// Admitted servers are reached through the stdio MCP client
/// (`oh-my-moda-mcp`): spawned lazily on first use, once per session. Servers
/// with only a `url` (HTTP／SSE) fail with an explicit "not yet supported"
/// error. The allow-list gate always runs before any transport is attempted.
#[derive(Clone)]
pub struct McpTool {
    /// Application settings.
    pub settings: Arc<Settings>,
    /// Allow-list of MCP servers loaded from `--mcp-config`.
    config: McpConfig,
    /// Whether `--strict-mcp-config` was passed.
    strict: bool,
    /// Whether `--restricted` was passed.
    restricted: bool,
    /// Session-scoped MCP clients (lazy, one spawn per server), shared with
    /// the per-server [`McpServerTool`]s exposed to the model.
    pool: Arc<McpClientPool>,
}

/// Naming limits: Anthropic allows at most 128 tool names; omda enforces 64.
const MAX_INDIVIDUAL_MCP_TOOLS: usize = 64;

/// A single MCP server tool exposed individually to the model as
/// `mcp__<server>__<tool>`. Its name, description and inputSchema come from
/// the server's `tools/list` result.
pub struct McpServerTool {
    pool: Arc<McpClientPool>,
    server: String,
    tool: Value,
}

impl McpServerTool {
    pub fn new(pool: Arc<McpClientPool>, server: &str, tool: Value) -> Self {
        Self {
            pool,
            server: server.to_string(),
            tool,
        }
    }

    fn tool_name(&self) -> &str {
        self.tool.get("name").and_then(Value::as_str).unwrap_or("")
    }
}

#[async_trait]
impl Tool for McpServerTool {
    fn name(&self) -> String {
        format!("mcp__{}__{}", self.server, self.tool_name())
    }

    fn description(&self) -> String {
        match self.tool.get("description").and_then(Value::as_str) {
            Some(d) => d.to_string(),
            None => format!("MCP tool on server '{}'", self.server),
        }
    }

    fn input_schema(&self) -> Value {
        self.tool
            .get("inputSchema")
            .cloned()
            .unwrap_or_else(|| json!({"type": "object", "properties": {}}))
    }

    async fn invoke(&self, args: Value) -> Result<Value, Error> {
        let tool_name = self.tool_name();
        let mut result = self.pool.client(&self.server).await?.call_tool(tool_name, args).await?;
        if result.get("isError").and_then(Value::as_bool) == Some(true) {
            return Err(anyhow!(
                "MCP tool '{}' on server '{}' returned an error",
                tool_name,
                self.server
            ));
        }
        if let Some(obj) = result.as_object_mut() {
            obj.remove("isError");
        }
        Ok(result)
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}

impl McpTool {
    /// Create an McpTool with no configured servers (standard mode).
    pub fn new(settings: Arc<Settings>) -> Self {
        Self::with_config(settings, McpConfig::empty(), false, false)
    }

    /// Create an McpTool with an explicit allow-list, strict flag, and restricted flag.
    pub fn with_config(settings: Arc<Settings>, config: McpConfig, strict: bool, restricted: bool) -> Self {
        Self::with_timeouts(settings, config, strict, restricted, McpTimeouts::from_env())
    }

    /// Like [`McpTool::with_config`] with explicit MCP timeouts (instead of
    /// `MCP_TIMEOUT`／`MCP_TOOL_TIMEOUT` from the environment).
    pub fn with_timeouts(
        settings: Arc<Settings>,
        config: McpConfig,
        strict: bool,
        restricted: bool,
        timeouts: McpTimeouts,
    ) -> Self {
        let pool = Arc::new(McpClientPool::new(config.clone(), timeouts).with_event_sink(super::mcp_events::session_sink()));
        Self {
            settings,
            config,
            strict,
            restricted,
            pool,
        }
    }

    /// Whether a server name is allowed by the loaded `--mcp-config`.
    fn approved_server(&self, name: &str) -> Option<&McpServerEntry> {
        self.config.get(name)
    }

    /// Enforce the allow-list. Returns the approved entry, or an error
    /// explaining why the server is refused.
    fn check_server(&self, name: &str) -> Result<&McpServerEntry> {
        if let Some(entry) = self.approved_server(name) {
            return Ok(entry);
        }
        if self.strict {
            Err(anyhow!(
                "strict-mcp-config: MCP server '{}' is not allowed: it is not listed in --mcp-config \
                 (strict mode permits only servers explicitly present in --mcp-config)",
                name
            ))
        } else {
            Err(anyhow!(
                "MCP server '{}' is not configured; pass --mcp-config <file> listing it to enable it",
                name
            ))
        }
    }

    /// Check if a command is allowed in restricted mode.
    fn check_command_allowed(&self, server: &McpServerEntry, command: &str) -> Result<()> {
        if self.restricted && !server.allowed_commands.is_empty() && !server.allowed_commands.contains(&command.to_string()) {
            Err(anyhow!("Command not allowed in restricted mode"))
        } else {
            Ok(())
        }
    }

    /// Expose each MCP server's `tools/list` result as an individual
    /// `mcp__<server>__<tool>` tool. Servers that fail to start or whose
    /// `tools/list` fails are not registered; the failure is logged (server
    /// name + reason) to `--debug` and stderr. Total individual tools are
    /// capped at [`MAX_INDIVIDUAL_MCP_TOOLS`] (moda 64 / Anthropic 128).
    pub async fn individual_tools(&self) -> Vec<McpServerTool> {
        let mut tools: Vec<McpServerTool> = Vec::new();
        for server in self.config.server_names() {
            let client = match self.pool.client(server).await {
                Ok(c) => c,
                Err(e) => {
                    debug::log("mcp", format!("MCP server '{server}' failed to start: {e:#}; not registering its tools"));
                    eprintln!("ommd: MCP server '{server}' failed to start: {e}");
                    continue;
                }
            };
            let list = match client.list_tools().await {
                Ok(l) => l,
                Err(e) => {
                    debug::log("mcp", format!("MCP server '{server}' tools/list failed: {e:#}; not registering its tools"));
                    eprintln!("ommd: MCP server '{server}' tools/list failed: {e}");
                    continue;
                }
            };
            let server_tools = list.get("tools").and_then(Value::as_array).cloned().unwrap_or_default();
            for tool in server_tools {
                if tools.len() >= MAX_INDIVIDUAL_MCP_TOOLS {
                    debug::log("mcp", format!("MCP individual tool cap {} reached; not registering further tools", MAX_INDIVIDUAL_MCP_TOOLS));
                    break;
                }
                let name = tool.get("name").and_then(Value::as_str).unwrap_or("");
                if name.is_empty() {
                    continue;
                }
                tools.push(McpServerTool::new(Arc::clone(&self.pool), server, tool));
            }
            if tools.len() >= MAX_INDIVIDUAL_MCP_TOOLS {
                break;
            }
        }
        tools
    }
}

#[async_trait]
impl Tool for McpTool {
    fn name(&self) -> String {
        "mcp".to_string()
    }

    fn description(&self) -> String {
        "Interact with MCP (Model Context Protocol) servers. Only servers explicitly listed in --mcp-config are reachable; --strict-mcp-config rejects any other server.".to_string()
    }

    fn input_schema(&self) -> Value {
        json!({
            "type": "object",
            "properties": {
                "operation": {
                    "type": "string",
                    "enum": ["list_servers", "call_tool", "read_resource"],
                    "description": "The operation to perform"
                },
                "server_name": {
                    "type": "string",
                    "description": "Name of the MCP server (must be present in --mcp-config)"
                },
                "tool_name": {
                    "type": "string",
                    "description": "Name of the tool to call on the server (call_tool only)"
                },
                "tool_args": {
                    "type": "object",
                    "description": "Arguments for the tool call (call_tool only)"
                },
                "resource_uri": {
                    "type": "string",
                    "description": "Resource URI to read (read_resource only)"
                }
            },
            "required": ["operation"]
        })
    }

    async fn invoke(&self, args: Value) -> Result<Value, Error> {
        let operation = args
            .get("operation")
            .and_then(|v| v.as_str())
            .ok_or_else(|| anyhow!("Missing or invalid 'operation' in mcp tool args"))?;

        match operation {
            "list_servers" => {
                let servers: Vec<Value> = self
                    .config
                    .server_names()
                    .into_iter()
                    .map(|name| {
                        let entry = &self.config.servers[name];
                        json!({
                            "name": name,
                            "command": entry.command,
                            "url": entry.url,
                        })
                    })
                    .collect();
                Ok(json!({
                    "strict_mcp_config": self.strict,
                    "source": if self.config.is_empty() { Value::Null } else { json!("--mcp-config") },
                    "servers": servers,
                }))
            }
            "call_tool" => {
                let server = args
                    .get("server_name")
                    .and_then(|v| v.as_str())
                    .ok_or_else(|| anyhow!("Missing or invalid 'server_name' for call_tool"))?;
                let approved = self.check_server(server)?;
                let tool_name = args
                    .get("tool_name")
                    .and_then(|v| v.as_str())
                    .ok_or_else(|| anyhow!("Missing or invalid 'tool_name' for call_tool"))?;
                self.check_command_allowed(approved, tool_name)?;
                let tool_args = args.get("tool_args").cloned().unwrap_or(Value::Null);
                let mut result = self.pool.client(server).await?.call_tool(tool_name, tool_args).await?;
                if result.get("isError").and_then(Value::as_bool) == Some(true) {
                    return Err(anyhow!(
                        "MCP tool '{}' on server '{}' returned an error: {}",
                        tool_name,
                        server,
                        content_text(&result)
                    ));
                }
                // Success: drop the (false) `isError` flag so the agent loop's
                // text heuristic (loop_.rs: contains "Error") does not flag it.
                if let Some(obj) = result.as_object_mut() {
                    obj.remove("isError");
                }
                Ok(result)
            }
            "read_resource" => {
                let server = args
                    .get("server_name")
                    .and_then(|v| v.as_str())
                    .ok_or_else(|| anyhow!("Missing or invalid 'server_name' for read_resource"))?;
                let _approved = self.check_server(server)?;
                let uri = args
                    .get("resource_uri")
                    .and_then(|v| v.as_str())
                    .ok_or_else(|| anyhow!("Missing or invalid 'resource_uri' for read_resource"))?;
                self.pool.client(server).await?.read_resource(uri).await
            }
            other => Err(anyhow!(
                "Unknown operation: '{}'. Supported operations: list_servers, call_tool, read_resource",
                other
            )),
        }
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}

/// Text of a `tools/call` result's `content` blocks, or the raw JSON when
/// there is no text block.
fn content_text(result: &Value) -> String {
    let texts: Vec<&str> = result
        .get("content")
        .and_then(Value::as_array)
        .map(|blocks| blocks.iter().filter_map(|b| b.get("text").and_then(Value::as_str)).collect())
        .unwrap_or_default();
    if texts.is_empty() {
        result.to_string()
    } else {
        texts.join("\n")
    }
}
