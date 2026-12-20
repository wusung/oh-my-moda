//! SA-305：連線＋`tools/list`（FR-287-01／05），以及組出要提供給模型的工具集合
//! （FR-287-07 名稱衝突、Lead OQ-3 長度上限、FR-287-09 deny 移除）。

use super::adapter::McpServerTool;
use super::hub::McpHub;
use super::report;
use crate::tool::mcp::{ListMcpResourcesTool, ReadMcpResourceTool};
use crate::tool::Tool;
use anyhow::Result;
use oh_my_moda_mcp::McpClientPool;
use serde_json::Value;
use std::collections::BTreeMap;
use std::sync::Arc;

/// Connect every configured server and fetch its tools, all servers in
/// parallel (NFR-287-02). Results come back in config order.
pub(crate) async fn connect_all(pool: &McpClientPool) -> Vec<(String, Result<Vec<Value>>)> {
    let names: Vec<String> = pool.config().server_names().into_iter().map(str::to_string).collect();
    let lists = futures::future::join_all(names.iter().map(|name| async move {
        let client = pool.client(name).await?;
        client.list_all_tools().await
    }))
    .await;
    names.into_iter().zip(lists).collect()
}

/// Build the `mcp__*` tools from the current listings. Same-name tools
/// (after normalization) are dropped together; names over `limit` are
/// dropped; tools covered by a specifier-less deny rule are hidden.
pub(crate) fn build(hub: &Arc<McpHub>, listings: &BTreeMap<String, Vec<Value>>, limit: usize) -> Vec<Arc<dyn Tool>> {
    let mut by_name: BTreeMap<&'static str, Vec<McpServerTool>> = BTreeMap::new();
    for (server, list) in listings {
        for entry in list {
            match McpServerTool::from_listing(hub, server, entry) {
                Some(tool) => by_name.entry(tool.name()).or_default().push(tool),
                None => report::nameless_tool(server),
            }
        }
    }
    let deny = &hub.settings.permissions.deny;
    let mut out: Vec<Arc<dyn Tool>> = Vec::new();
    for (name, mut tools) in by_name {
        if tools.len() > 1 {
            report::name_conflict(name, &tools);
            continue;
        }
        let tool = tools.remove(0);
        let len = name.chars().count();
        if len > limit {
            report::name_too_long(&tool, len, limit);
            continue;
        }
        if let Some(rule) = oh_my_moda_config::mcp_rules::hidden_by_deny(deny, &tool.server_norm, &tool.tool_norm) {
            report::debug(&format!("MCP tool {name} hidden by deny rule {rule}"));
            continue;
        }
        out.push(Arc::new(tool));
    }
    out
}

/// Lead OQ-2: the resource tools, while at least one server is connected
/// (not cached by the hub: they hold it strongly).
pub(crate) fn resource_tools(hub: &Arc<McpHub>, connected: bool) -> Vec<Arc<dyn Tool>> {
    if !connected {
        return Vec::new();
    }
    let list: Arc<dyn Tool> = Arc::new(ListMcpResourcesTool::new(hub.clone()));
    let read: Arc<dyn Tool> = Arc::new(ReadMcpResourceTool::new(hub.clone()));
    [list, read]
        .into_iter()
        .filter(|t| !oh_my_moda_config::tool_rules::builtin_fully_denied(&hub.settings, t.name()))
        .collect()
}
