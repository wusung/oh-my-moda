//! 代理定義的內嵌 MCP 伺服器：子代理執行期間啟動，結束後關閉（REQ-332 第 3 段）。
//!
//! 只在 `run_subagent` 呼叫；不改 `agent.mcp`，不碰主會話的 MCP 工具。

use crate::agent::Agent;
use crate::tool::mcp::McpSession;
use oh_my_moda_config::mcp::McpConfig;
use oh_my_moda_config::tool_names::canonical;
use std::collections::HashSet;
use std::sync::{Arc, LazyLock, Mutex};

/// 已印過的內嵌 MCP 伺服器警告，同一代理＋同一名稱在整個行程只印一次。
static WARNED: LazyLock<Mutex<HashSet<(String, String)>>> = LazyLock::new(Mutex::default);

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

/// 啟動代理定義的內嵌 MCP 伺服器，把工具加進 `agent.tools`。
/// `parent` 是主會話的 MCP 會話（沒有則為 `None`）。
pub(crate) async fn start(agent: &mut Agent, parent: Option<Arc<McpSession>>) -> anyhow::Result<InlineMcp> {
    let Some(type_name) = agent.default_agent_type() else {
        return Ok(InlineMcp(None));
    };
    let Some(def) = agent.subagent_manager.get_agent_type(type_name) else {
        return Ok(InlineMcp(None));
    };
    if def.mcp.inline.servers.is_empty() && def.mcp.refs.is_empty() {
        return Ok(InlineMcp(None));
    }

    let agent_name = def.name.clone();

    // refs：主會話沒有設定的名稱，警告一次。
    for name in &def.mcp.refs {
        let missing = parent.as_ref().map_or(true, |p| !p.has_server(name));
        if missing {
            let key = (agent_name.clone(), name.clone());
            if WARNED.lock().unwrap_or_else(|e| e.into_inner()).insert(key.clone()) {
                eprintln!(
                    "warning: 代理 '{agent_name}' 引用的 MCP 伺服器 '{name}' 主會話未設定，已略過"
                );
            }
        }
    }

    // inline：與主會話同名的不啟動，警告一次；其餘加入 config。
    let mut config = McpConfig::default();
    for (name, server) in &def.mcp.inline.servers {
        if let Some(p) = parent.as_deref() {
            if p.has_server(name) {
                let key = (agent_name.clone(), name.clone());
                if WARNED.lock().unwrap_or_else(|e| e.into_inner()).insert(key.clone()) {
                    eprintln!(
                        "warning: 代理 '{agent_name}' 的內嵌 MCP 伺服器 '{name}' 與主會話重複，已略過"
                    );
                }
                continue;
            }
        }
        config.servers.insert(name.clone(), server.clone());
    }

    if config.servers.is_empty() {
        return Ok(InlineMcp(None));
    }

    let restricted = def.mcp.restricted;
    let session = McpSession::new(
        agent.settings.clone(),
        config,
        false, // strict：--strict-mcp-config 不影響代理定義的內嵌伺服器（第 2 段 from_flag）
        restricted,
        agent.model.max_tool_name_len(),
    );
    for w in session.missing_variable_warnings() {
        eprintln!("{w}");
    }
    session.start_and_wait(None).await;

    let session = Arc::new(session);
    let mut new_tools = session.server_tools();
    let disallowed: HashSet<String> = def
        .disallowed_tools
        .as_deref()
        .unwrap_or(&[])
        .iter()
        .map(|t| canonical(t))
        .collect();
    new_tools.retain(|t| !disallowed.contains(&canonical(&t.name())));
    for tool in new_tools.drain(..) {
        agent.tools.insert(tool.name(), tool);
    }

    if agent.tools.is_empty() {
        session.shutdown().await;
        return Err(anyhow::anyhow!("{}", zero_tools_text(&agent_name)));
    }

    Ok(InlineMcp(Some(session)))
}

/// `would be spawned with zero tools` 錯誤文字，與 `tool/agent.rs` 共用。
pub(crate) fn zero_tools_text(agent_name: &str) -> String {
    format!(
        "Agent '{agent_name}' would be spawned with zero tools — refusing. Its tools and disallowedTools leave no usable tool; fix the agent definition."
    )
}

#[cfg(test)]
mod tests;
