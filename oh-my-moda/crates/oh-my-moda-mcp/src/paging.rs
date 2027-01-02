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

    /// `list_tools` for the first listing after connecting: a connection error, a
    /// dropped connection or 5xx is retried up to 3 times (REQ-319 FR-319-20); 4xx,
    /// 429 and timeouts are not. All attempts together stay within `MCP_TIMEOUT`.
    pub async fn list_tools_with_retry(&self) -> Result<Vec<Value>> {
        self.retried_list("tools/list", "tools", self.timeouts().startup, "MCP_TIMEOUT").await
    }

    /// Every resource of the server; bounded by `MCP_TOOL_TIMEOUT`.
    pub async fn list_resources(&self) -> Result<Vec<Value>> {
        self.list_resources_raw().await.map_err(retry::strip)
    }

    /// `list_resources` with the same retry rule and total limit as [`Self::list_tools_with_retry`] (FR-319-20).
    pub async fn list_resources_with_retry(&self) -> Result<Vec<Value>> {
        self.retried_list("resources/list", "resources", self.timeouts().request, "MCP_TOOL_TIMEOUT").await
    }

    /// Every prompt of the server, following `nextCursor` to the end. Bounded by the
    /// startup timeout (`MCP_TIMEOUT`) (FR-314-06).
    pub async fn list_prompts(&self) -> Result<Vec<Value>> {
        self.list_all("prompts/list", "prompts", self.timeouts().startup, "MCP_TIMEOUT").await.map_err(retry::strip)
    }

    /// Every event the server offers through `events/list`. A server that does
    /// not offer the events extension returns an empty list without sending any
    /// request (REQ-261 FR-261-08, lead 裁決 1).
    pub async fn list_events(&self) -> Result<Vec<Value>> {
        if !self.offers_events() {
            return Ok(Vec::new());
        }
        self.list_all("events/list", "events", self.timeouts().request, "MCP_TOOL_TIMEOUT")
            .await
            .map_err(retry::strip)
    }

    async fn list_resources_raw(&self) -> Result<Vec<Value>> {
        self.list_all("resources/list", "resources", self.timeouts().request, "MCP_TOOL_TIMEOUT").await
    }

    /// 探索重試：所有嘗試與等待合計不超過 `limit`（裁決 6：整體仍受原本的時間上限限制）。
    async fn retried_list(&self, method: &str, key: &str, limit: Duration, limit_var: &str) -> Result<Vec<Value>> {
        let attempts = retry::run(method, retry::Policy::Discovery, move || self.list_all(method, key, limit, limit_var));
        match tokio::time::timeout(limit, attempts).await {
            Ok(result) => result,
            Err(_) => Err(self.timed_out(method, limit, limit_var)),
        }
    }

    async fn list_all(&self, method: &str, key: &str, limit: Duration, limit_var: &str) -> Result<Vec<Value>> {
        let pages = self.pages(method, key, limit, limit_var);
        tokio::time::timeout(limit, pages).await.unwrap_or_else(|_| Err(self.timed_out(method, limit, limit_var)))
    }

    fn timed_out(&self, method: &str, limit: Duration, limit_var: &str) -> anyhow::Error {
        anyhow!(
            "MCP server '{}' timed out after {} ms waiting for all pages of '{}' (override with {} in milliseconds)",
            self.name(),
            limit.as_millis(),
            method,
            limit_var
        )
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
