//! MCP resources as Claude Code's `ListMcpResourcesTool`／`ReadMcpResourceTool`
//! (SA-305, Lead OQ-2). The former generic `mcp` tool is no longer offered to
//! the model: tool calls go through the individual `mcp__<server>__<tool>`
//! tools ([`crate::tool::mcp_tool`]). Both tools are registered only while at
//! least one server is connected; `--strict-mcp-config` (REQ-052) is enforced
//! by [`McpHub`]'s allow-list check.

use crate::tool::mcp_tool::McpHub;
use crate::tool::Tool;
use anyhow::{anyhow, Result};
use async_trait::async_trait;
use serde_json::{json, Value};
use std::any::Any;
use std::sync::Arc;

/// Lists `resources/list` of one server (`server`) or of every connected server.
pub struct ListMcpResourcesTool {
    hub: Arc<McpHub>,
}

impl ListMcpResourcesTool {
    pub fn new(hub: Arc<McpHub>) -> Self {
        Self { hub }
    }
}

#[async_trait]
impl Tool for ListMcpResourcesTool {
    fn name(&self) -> &'static str {
        "ListMcpResourcesTool"
    }

    fn description(&self) -> &'static str {
        "List resources exposed by connected MCP servers. Pass `server` to list one server; omit it to list every connected server."
    }

    fn input_schema(&self) -> Value {
        json!({
            "type": "object",
            "properties": {
                "server": {"type": "string", "description": "Optional server name to list resources from"}
            }
        })
    }

    async fn invoke(&self, args: Value) -> Result<Value> {
        let servers = match args.get("server").and_then(Value::as_str) {
            Some(server) => {
                self.hub.check_server(server)?;
                vec![server.to_string()]
            }
            None => self.hub.connected_servers().await,
        };
        let mut out = Vec::new();
        for server in servers {
            let listed = self.hub.pool.client(&server).await?.list_resources().await?;
            for resource in listed.get("resources").and_then(Value::as_array).into_iter().flatten() {
                let mut resource = resource.clone();
                if let Some(obj) = resource.as_object_mut() {
                    obj.insert("server".into(), json!(server));
                }
                out.push(resource);
            }
        }
        Ok(Value::Array(out))
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}

/// Reads one resource (`resources/read`) from a named server.
pub struct ReadMcpResourceTool {
    hub: Arc<McpHub>,
}

impl ReadMcpResourceTool {
    pub fn new(hub: Arc<McpHub>) -> Self {
        Self { hub }
    }
}

#[async_trait]
impl Tool for ReadMcpResourceTool {
    fn name(&self) -> &'static str {
        "ReadMcpResourceTool"
    }

    fn description(&self) -> &'static str {
        "Read a specific resource from an MCP server, identified by server name and resource URI."
    }

    fn input_schema(&self) -> Value {
        json!({
            "type": "object",
            "properties": {
                "server": {"type": "string", "description": "The MCP server name"},
                "uri": {"type": "string", "description": "The resource URI to read"}
            },
            "required": ["server", "uri"]
        })
    }

    async fn invoke(&self, args: Value) -> Result<Value> {
        let server = args
            .get("server")
            .and_then(Value::as_str)
            .ok_or_else(|| anyhow!("Missing or invalid 'server' for ReadMcpResourceTool"))?;
        self.hub.check_server(server)?;
        let uri = args
            .get("uri")
            .and_then(Value::as_str)
            .ok_or_else(|| anyhow!("Missing or invalid 'uri' for ReadMcpResourceTool"))?;
        self.hub.pool.client(server).await?.read_resource(uri).await
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}
