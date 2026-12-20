//! SA-305 FR-287-03／04：一個 MCP 工具＝一個 [`Tool`]（`mcp__<server>__<tool>`）。

use super::hub::McpHub;
use super::naming::{intern, normalize, tool_name};
use crate::tool::Tool;
use anyhow::{anyhow, Result};
use async_trait::async_trait;
use serde_json::{json, Value};
use std::any::Any;
use std::sync::{Arc, Weak};

/// Adapter that forwards calls to one tool of one MCP server.
pub struct McpServerTool {
    /// Weak: the hub caches its adapters, so a strong reference would keep
    /// the hub (and its server processes) alive forever.
    hub: Weak<McpHub>,
    /// Server name as configured (`--mcp-config`).
    server: String,
    /// Tool name as returned by `tools/list` (sent back in `tools/call`).
    raw: String,
    /// Normalized server／tool names (permission rules match these).
    pub(crate) server_norm: String,
    pub(crate) tool_norm: String,
    name: &'static str,
    description: &'static str,
    schema: Value,
}

impl McpServerTool {
    /// Build the adapter from one `tools/list` entry; `None` when it has no name.
    pub(crate) fn from_listing(hub: &Arc<McpHub>, server: &str, entry: &Value) -> Option<Self> {
        let raw = entry.get("name")?.as_str()?.to_string();
        let description = entry.get("description").and_then(Value::as_str).unwrap_or("");
        let schema = entry
            .get("inputSchema")
            .cloned()
            .unwrap_or_else(|| json!({"type": "object", "properties": {}}));
        Some(Self {
            hub: Arc::downgrade(hub),
            server: server.to_string(),
            name: intern(&tool_name(server, &raw)),
            server_norm: normalize(server),
            tool_norm: normalize(&raw),
            raw,
            description: intern(description),
            schema,
        })
    }

    /// Server name as configured.
    pub fn server(&self) -> &str {
        &self.server
    }

    /// Original (not normalized) tool name.
    pub fn raw_name(&self) -> &str {
        &self.raw
    }
}

#[async_trait]
impl Tool for McpServerTool {
    fn name(&self) -> &'static str {
        self.name
    }

    fn description(&self) -> &'static str {
        self.description
    }

    fn input_schema(&self) -> Value {
        self.schema.clone()
    }

    async fn invoke(&self, args: Value) -> Result<Value> {
        let hub = self.hub.upgrade().ok_or_else(|| anyhow!("MCP servers of this session are already shut down"))?;
        hub.check_restricted(&self.server, &self.raw)?;
        let client = hub.pool.client(&self.server).await?;
        let mut result = client.call_tool(&self.raw, args).await?;
        if result.get("isError").and_then(Value::as_bool) == Some(true) {
            return Err(anyhow!(
                "MCP tool '{}' on server '{}' returned an error: {}",
                self.raw,
                self.server,
                content_text(&result)
            ));
        }
        // Success: drop the (false) `isError` flag so the agent loop's text
        // heuristic does not flag it.
        if let Some(obj) = result.as_object_mut() {
            obj.remove("isError");
        }
        Ok(result)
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
