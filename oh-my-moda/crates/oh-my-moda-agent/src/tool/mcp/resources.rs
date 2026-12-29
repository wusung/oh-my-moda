//! Claude Code's two MCP resource tools (REQ-287 FR-287-08, OQ-2).

use super::McpSession;
use crate::tool::Tool;
use anyhow::{anyhow, Result};
use async_trait::async_trait;
use serde_json::{json, Value};
use std::any::Any;
use std::sync::Arc;

/// Lists the resources of one or all connected servers.
pub struct ListMcpResourcesTool(pub(super) Arc<McpSession>);

/// Reads one resource by URI.
pub struct ReadMcpResourceTool(pub(super) Arc<McpSession>);

impl McpSession {
    /// A server that is still connecting (or retrying) is not waited for: resource
    /// tools answer at once instead of holding the server's connection lock (REQ-319 FR-319-18).
    pub(super) fn ensure_connected(&self, server: &str) -> Result<()> {
        if self.connected_servers().iter().any(|s| s == server) {
            return Ok(());
        }
        Err(anyhow!(
            "MCP server '{server}' is not connected yet (it is still starting, or it failed to start); try again later"
        ))
    }

    /// Resources of `server`, each tagged with its server name. MCP Apps UI
    /// pages are left out: they are meant for a host application.
    async fn resources(&self, server: &str) -> Result<Vec<Value>> {
        self.check_server(server)?;
        self.ensure_connected(server)?;
        let mut resources = self.pool.client(server).await?.list_resources_with_retry().await?;
        resources.retain(|r| !r["uri"].as_str().unwrap_or_default().starts_with("ui://"));
        for resource in resources.iter_mut().filter_map(Value::as_object_mut) {
            resource.insert("server".to_string(), json!(server));
        }
        Ok(resources)
    }
}

#[async_trait]
impl Tool for ListMcpResourcesTool {
    fn name(&self) -> String {
        "ListMcpResourcesTool".to_string()
    }

    fn description(&self) -> String {
        "Lists resources exposed by connected MCP servers. Each resource carries a 'server' field naming its server."
            .to_string()
    }

    fn input_schema(&self) -> Value {
        json!({
            "type": "object",
            "properties": {
                "server": {"type": "string", "description": "Only list the resources of this server (optional)"}
            }
        })
    }

    fn read_only_hint(&self) -> bool {
        true
    }

    async fn invoke(&self, args: Value) -> Result<Value> {
        if let Some(server) = args.get("server").and_then(Value::as_str) {
            return Ok(json!({"resources": self.0.resources(server).await?}));
        }
        let servers = self.0.connected_servers();
        let lists = futures::future::join_all(servers.iter().map(|s| self.0.resources(s))).await;
        let mut resources = Vec::new();
        let mut unavailable = Vec::new();
        for (server, list) in servers.iter().zip(lists) {
            match list {
                Ok(list) => resources.extend(list),
                Err(e) => unavailable.push(json!({"server": server, "reason": format!("{e:#}")})),
            }
        }
        let mut result = json!({"resources": resources});
        if !unavailable.is_empty() {
            result["unavailable"] = json!(unavailable);
        }
        Ok(result)
    }

    fn as_any(&self) -> &(dyn Any + 'static) {
        self
    }
}

#[async_trait]
impl Tool for ReadMcpResourceTool {
    fn name(&self) -> String {
        "ReadMcpResourceTool".to_string()
    }

    fn description(&self) -> String {
        "Reads a specific MCP resource, identified by server name and resource URI.".to_string()
    }

    fn input_schema(&self) -> Value {
        json!({
            "type": "object",
            "properties": {
                "server": {"type": "string", "description": "Name of the MCP server"},
                "uri": {"type": "string", "description": "URI of the resource to read"}
            },
            "required": ["server", "uri"]
        })
    }

    fn read_only_hint(&self) -> bool {
        true
    }

    async fn invoke(&self, args: Value) -> Result<Value> {
        let text = |key: &str| {
            args.get(key).and_then(Value::as_str).ok_or_else(|| anyhow!("Missing or invalid '{key}' for ReadMcpResourceTool"))
        };
        let (server, uri) = (text("server")?, text("uri")?);
        self.0.check_server(server)?;
        self.0.ensure_connected(server)?;
        self.0.pool.client(server).await?.read_resource(uri).await
    }

    fn as_any(&self) -> &(dyn Any + 'static) {
        self
    }
}
