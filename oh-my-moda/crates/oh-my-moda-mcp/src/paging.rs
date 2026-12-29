//! Cursor pagination for the `*/list` methods (REQ-287 FR-287-01).

use crate::client::McpClient;
use crate::retry;
use anyhow::{anyhow, Result};
use serde_json::{json, Value};
use std::collections::HashSet;
use std::time::Duration;

impl McpClient {
    /// Every tool of the server, following `nextCursor` to the end. All pages
    /// together are bounded by the startup timeout (`MCP_TIMEOUT`).
    pub async fn list_tools(&self) -> Result<Vec<Value>> {
        self.list_all("tools/list", "tools", self.timeouts().startup, "MCP_TIMEOUT").await.map_err(retry::strip)
    }

    /// `list_tools` for the first listing after connecting: a connection error or 5xx is
    /// retried up to 3 times (REQ-319 FR-319-20); 4xx and timeouts are not.
    pub async fn list_tools_with_retry(&self) -> Result<Vec<Value>> {
        retry::run("tools/list", move || self.list_all("tools/list", "tools", self.timeouts().startup, "MCP_TIMEOUT")).await
    }

    /// Every resource of the server; bounded by `MCP_TOOL_TIMEOUT`.
    pub async fn list_resources(&self) -> Result<Vec<Value>> {
        self.list_resources_raw().await.map_err(retry::strip)
    }

    /// `list_resources` with the same retry rule as [`Self::list_tools_with_retry`] (FR-319-20).
    pub async fn list_resources_with_retry(&self) -> Result<Vec<Value>> {
        retry::run("resources/list", move || self.list_resources_raw()).await
    }

    async fn list_resources_raw(&self) -> Result<Vec<Value>> {
        self.list_all("resources/list", "resources", self.timeouts().request, "MCP_TOOL_TIMEOUT").await
    }

    async fn list_all(&self, method: &str, key: &str, limit: Duration, limit_var: &str) -> Result<Vec<Value>> {
        let pages = self.pages(method, key, limit, limit_var);
        tokio::time::timeout(limit, pages).await.unwrap_or_else(|_| {
            Err(anyhow!(
                "MCP server '{}' timed out after {} ms waiting for all pages of '{}' (override with {} in milliseconds)",
                self.name(),
                limit.as_millis(),
                method,
                limit_var
            ))
        })
    }

    async fn pages(&self, method: &str, key: &str, limit: Duration, limit_var: &str) -> Result<Vec<Value>> {
        let mut items = Vec::new();
        let mut seen = HashSet::new();
        let mut params = json!({});
        loop {
            let mut page = self.request_within_raw(method, params, limit, limit_var).await?;
            if let Some(list) = page.get_mut(key).and_then(Value::as_array_mut) {
                items.append(list);
            }
            let Some(cursor) = page.get("nextCursor").and_then(Value::as_str).filter(|c| !c.is_empty()) else {
                return Ok(items);
            };
            if !seen.insert(cursor.to_string()) {
                oh_my_moda_config::debug::log(
                    "mcp",
                    format!("MCP server '{}' repeated {method} cursor {cursor:?}; stopped paging", self.name()),
                );
                return Ok(items);
            }
            params = json!({"cursor": cursor});
        }
    }
}
