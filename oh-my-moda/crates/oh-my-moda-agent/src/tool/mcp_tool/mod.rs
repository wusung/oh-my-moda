//! SA-305／REQ-287：MCP server 的工具以 `mcp__<server>__<tool>` 個別工具提供給模型。
//!
//! 註冊只有一處（NFR-287-01）：[`install`] 把 session 的 [`McpHub`] 放進工具表
//! （內部項目 [`HUB_KEY`]，不送給模型）。工具探索需要 async I/O，延到 agentic loop
//! 每次送模型請求前的 [`sync_tools`]：第一次平行連線＋`tools/list`，之後依
//! `list_changed` 重整，並依端點的工具名上限（`Model::tool_name_limit`）篩選。

mod adapter;
mod discover;
mod hub;
mod naming;
mod report;

pub use adapter::McpServerTool;
pub use hub::McpHub;
pub use naming::{normalize, plugin_tool_name, tool_name};

use crate::agent::Agent;
use crate::tool::mcp::{ListMcpResourcesTool, ReadMcpResourceTool};
use crate::tool::Tool;
use anyhow::{anyhow, Result};
use async_trait::async_trait;
use oh_my_moda_config::mcp::McpConfig;
use oh_my_moda_config::permission_rules::RuleDecision;
use oh_my_moda_config::settings::Settings;
use serde_json::Value;
use std::any::Any;
use std::collections::HashMap;
use std::sync::Arc;

/// Tool-table key of the hub entry (the former generic `mcp` tool name;
/// `--tools mcp` still enables MCP servers).
pub const HUB_KEY: &str = "mcp";

/// Register the session's MCP servers (the only MCP registration point).
/// Nothing is registered without configured servers.
pub fn install(agent: &mut Agent, settings: Arc<Settings>, config: McpConfig, strict: bool, restricted: bool) {
    if !config.is_empty() {
        agent.register_tool(McpHubEntry(McpHub::new(settings, config, strict, restricted)));
    }
}

/// Refresh the MCP tools in `tools` from the hub entry (if any): removes the
/// previous MCP tools and inserts the current set for `limit`.
pub async fn sync_tools(tools: &mut HashMap<String, Arc<dyn Tool>>, limit: usize) {
    let Some(hub) = tools.get(HUB_KEY).and_then(|t| t.as_any().downcast_ref::<McpHubEntry>()).map(|e| e.0.clone())
    else {
        return;
    };
    let current = hub.tools(limit).await;
    tools.retain(|_, t| !is_mcp_tool(t.as_ref()));
    for tool in current {
        tools.insert(tool.name().to_string(), tool);
    }
}

/// Whether `tool` is the hub entry (never offered to the model).
pub fn is_hub(tool: &dyn Tool) -> bool {
    tool.as_any().is::<McpHubEntry>()
}

fn is_mcp_tool(tool: &dyn Tool) -> bool {
    let any = tool.as_any();
    any.is::<McpServerTool>() || any.is::<ListMcpResourcesTool>() || any.is::<ReadMcpResourceTool>()
}

/// FR-287-09: rule decision for a registered MCP tool (`None` for other tools).
pub fn rule_decision(
    tools: &HashMap<String, Arc<dyn Tool>>,
    name: &str,
    settings: &Settings,
    args: &Value,
) -> Option<RuleDecision> {
    let tool = tools.get(name)?.as_any().downcast_ref::<McpServerTool>()?;
    let p = &settings.permissions;
    Some(oh_my_moda_config::mcp_rules::evaluate(&p.allow, &p.ask, &p.deny, &tool.server_norm, &tool.tool_norm, args))
}

/// Tool-table entry carrying the hub; excluded from the model's tool list.
pub struct McpHubEntry(pub Arc<McpHub>);

#[async_trait]
impl Tool for McpHubEntry {
    fn name(&self) -> &'static str {
        HUB_KEY
    }

    fn description(&self) -> &'static str {
        "internal: MCP servers of this session (tools are offered as mcp__<server>__<tool>)"
    }

    async fn invoke(&self, _args: Value) -> Result<Value> {
        Err(anyhow!("Tool mcp not found: MCP tools are offered individually as mcp__<server>__<tool>"))
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}
