//! 代理定義的內嵌 MCP 伺服器：子代理執行期間啟動，結束後關閉（REQ-332 第 3 段）。
//!
//! 只在 `run_subagent` 呼叫；不改 `agent.mcp`，不碰主會話的 MCP 工具。

use crate::agent::Agent;
use super::AgentType;
use crate::subagent::files::clean;
use crate::subagent::tool_filter::ToolFilter;
use crate::tool::mcp::{McpRefusals, McpSession};
use futures::future::BoxFuture;
use oh_my_moda_config::mcp::McpConfig;
use std::collections::HashSet;
use std::sync::{Arc, LazyLock, Mutex};

/// 已印過的警告。
static WARNED: LazyLock<Mutex<HashSet<String>>> = LazyLock::new(Mutex::default);

/// 一次代理執行期間的內嵌伺服器。
pub(crate) struct InlineMcp(Option<Arc<McpSession>>);

impl InlineMcp {
    /// 斷線並等行程結束。
    pub(crate) async fn finish(self) {
        if let Some(session) = self.0 {
            session.shutdown().await;
        }
    }
}

/// 代理定義中要啟動的內嵌伺服器。引用不到與同名的印警告並略過。
pub(crate) fn select(def: &AgentType, in_main: impl Fn(&str) -> bool) -> McpConfig {
    let mut config = McpConfig::default();
    for name in def.mcp.refs.iter().filter(|n| !in_main(n)) {
        warn_once(&def.name, name, "主會話沒有設定這個伺服器，已略過");
    }
    for (name, server) in &def.mcp.inline.servers {
        if in_main(name) {
            warn_once(&def.name, name, "與主會話的伺服器同名，使用主會話的，內嵌的不啟動");
        } else {
            config.servers.insert(name.clone(), server.clone());
        }
    }
    config
}

/// 啟動代理定義的內嵌 MCP 伺服器，把工具加進 `agent.tools`。
/// `parent` 是主會話的 MCP 會話（沒有則為 `None`）。
/// 放在堆上：子代理在父代理的堆疊上執行，這段狀態不可內嵌在 `run_subagent`。
pub(crate) fn start(agent: &mut Agent, parent: Option<Arc<McpSession>>) -> BoxFuture<'_, anyhow::Result<InlineMcp>> {
    Box::pin(start_servers(agent, parent))
}

async fn start_servers(agent: &mut Agent, parent: Option<Arc<McpSession>>) -> anyhow::Result<InlineMcp> {
    let Some(def) = agent.default_agent_type().and_then(|n| agent.subagent_manager.get_agent_type(n)) else {
        return Ok(InlineMcp(None));
    };
    let in_main = |name: &str| parent.as_ref().is_some_and(|p| p.has_server(name));
    let mut config = select(&def, in_main);
    let mut inline = InlineMcp(None);
    if !config.servers.is_empty() {
        // `--strict-mcp-config` 已由 `mcp_servers::gate` 處理，這裡不再限制。
        let max_name = agent.model.max_tool_name_len();
        let session = McpSession::new(agent.settings.clone(), config, false, def.mcp.restricted, max_name, McpRefusals::new());
        for warning in session.missing_variable_warnings() {
            oh_my_moda_config::terminal_output::print(|| eprintln!("{warning}"));
        }
        session.start_and_wait(None).await;
        let session = Arc::new(session);
        // 不受 `tools` 限制，但 `disallowedTools` 有效（可以是 `mcp__<伺服器>`）。
        let filter = ToolFilter::new(None, def.disallowed_tools.as_deref());
        for tool in session.server_tools().into_iter().filter(|t| filter.allows(&t.name())) {
            agent.tools.insert(tool.name(), tool);
        }
        inline = InlineMcp(Some(session));
    }
    // 有內嵌伺服器的代理在 `validate_args` 略過了這項檢查。
    if !def.mcp.inline.servers.is_empty() && agent.tools.is_empty() {
        inline.finish().await;
        anyhow::bail!(zero_tools_text(&def.name));
    }
    Ok(inline)
}

/// 警告印到 stderr；同一代理、同一伺服器、同一原因只印一次。不含設定內容。
fn warn_once(agent: &str, server: &str, why: &str) {
    let text = clean(&format!("warning: 代理 {agent} 的 MCP 伺服器 {server}：{why}"));
    if WARNED.lock().map_or(true, |mut warned| warned.insert(text.clone())) {
        oh_my_moda_config::terminal_output::print(|| eprintln!("{text}"));
    }
}

/// `would be spawned with zero tools` 錯誤文字，與 `tool/agent.rs` 共用。
pub(crate) fn zero_tools_text(agent_name: &str) -> String {
    format!(
        "Agent '{agent_name}' would be spawned with zero tools — refusing. Its tools and disallowedTools leave no usable tool; fix the agent definition."
    )
}

#[cfg(test)]
mod tests;
