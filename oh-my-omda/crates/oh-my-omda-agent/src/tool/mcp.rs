use crate::tool::Tool;
use async_trait::async_trait;
use serde_json::{json, Value};
use std::any::Any;
use std::sync::Arc;
use oh_my_omda_config::settings::Settings;
use oh_my_omda_config::mcp::{McpConfig, McpServerEntry};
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
/// Note: no MCP transport (stdio/HTTP JSON-RPC) is implemented in this build,
/// so admitted servers fail at the transport step with a clear error; the
/// allow-list gate runs before any transport is attempted.
pub struct McpTool {
    /// Application settings.
    pub settings: Arc<Settings>,
    /// Allow-list of MCP servers loaded from `--mcp-config`.
    config: McpConfig,
    /// Whether `--strict-mcp-config` was passed.
    strict: bool,
    /// Whether `--restricted` was passed.
    restricted: bool,
}

impl McpTool {
    /// Create an McpTool with no configured servers (standard mode).
    pub fn new(settings: Arc<Settings>) -> Self {
        Self::with_config(settings, McpConfig::empty(), false, false)
    }

    /// Create an McpTool with an explicit allow-list, strict flag, and restricted flag.
    pub fn with_config(settings: Arc<Settings>, config: McpConfig, strict: bool, restricted: bool) -> Self {
        Self {
            settings,
            config,
            strict,
            restricted,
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
}

#[async_trait]
impl Tool for McpTool {
    fn name(&self) -> &'static str {
        "mcp"
    }

    fn description(&self) -> &'static str {
        "Interact with MCP (Model Context Protocol) servers. Only servers explicitly listed in --mcp-config are reachable; --strict-mcp-config rejects any other server."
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
                Err(anyhow!(
                    "MCP server '{}' is approved by --mcp-config, but no MCP transport is implemented in this build; cannot call tool '{}'",
                    server, tool_name
                ))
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
                Err(anyhow!(
                    "MCP server '{}' is approved by --mcp-config, but no MCP transport is implemented in this build; cannot read resource '{}'",
                    server, uri
                ))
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
