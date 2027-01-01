//! `--agent` 選擇主會話代理，並套用其設定（系統提示、工具、模型）到主會話。
//! `-p` 與互動模式共用此模組（NFR-035-04）。
//! 對標 Claude Code：`--agent` 優先於設定 `agent`；代理名不存在時呼叫方須以 1 結束
//! 且不送任何模型請求；設定 `agent` 名稱不存在時靜默忽略（CC t21 / AC-035-12）。

use crate::agent::Agent;
use crate::subagent::{AgentType, SubagentManager};
use crate::subagent::mcp_run;
use oh_my_moda_config::mcp::McpConfig;
use oh_my_moda_config::mcp_names::normalize;
use oh_my_moda_config::tool_names::canonical;

/// 已解析的主會話代理，供 CLI 層（`-p` 與互動模式）套用到 `Agent` 上。
#[derive(Debug, Clone)]
pub struct SessionAgent {
    pub name: String,
    pub prompt: String,
    /// `Some(clean)` 時只提供這些工具；`None` 時保留預設工具。
    pub tools: Option<Vec<String>>,
    /// 從預設工具清單移除這些工具（與 `tools` 互斥使用，兩者皆給時以 `tools` 為準）。
    pub disallowed_tools: Option<Vec<String>>,
    /// 代理指定的模型；`--model` 優先於此欄位（OQ-3）。
    pub model: Option<String>,
    /// `--agents` 的 `initialPrompt`：作為第一個 user turn，前置於使用者 prompt。
    pub initial_prompt: Option<String>,
    /// 內建代理標記：內建代理作為主會話時只限制工具，不改系統提示與模型（FR-035-06）。
    pub is_builtin: bool,
    /// 由 repo 內的代理檔定義；`model` 不能更換供應商（FR-323-09）。
    pub from_repo: bool,
}

impl SessionAgent {
    fn from_agent_type(at: &AgentType) -> Self {
        SessionAgent {
            name: at.name.clone(),
            prompt: at.prompt.clone(),
            tools: if at.tools.is_empty() { None } else { Some(at.tools.clone()) },
            disallowed_tools: at.disallowed_tools.clone(),
            model: at.model.clone(),
            initial_prompt: at.initial_prompt.clone(),
            is_builtin: at.is_builtin,
            from_repo: at.from_repo,
        }
    }
}

/// 代理作為主會話時，是否取代系統提示：prompt 非空且非內建代理。
/// 內建代理只限制工具，不改系統提示與模型（FR-035-06）。
pub fn agent_replaces_system_prompt(at: &AgentType) -> bool {
    !at.is_builtin && !at.prompt.is_empty()
}

/// 主會話代理的系統提示內容（僅代理 prompt，不加 `You are running as agent type` 前綴）。
pub fn agent_system_prompt(at: &AgentType) -> Option<String> {
    if agent_replaces_system_prompt(at) {
        Some(at.prompt.clone())
    } else {
        None
    }
}

/// 主會話代理的內嵌 MCP 伺服器併入 `config`（REQ-332 P8）。要在建立 `McpSession` 之前呼叫；
/// 沒有主會話代理時不做任何事。
pub fn join_mcp_servers(agent: &mut Agent, config: &mut McpConfig) {
    let Some(def) = agent.default_agent_type().and_then(|n| agent.subagent_manager.get_agent_type(n)) else { return };
    let own = mcp_run::select(&def, |name| config.servers.keys().any(|s| normalize(s) == normalize(name)));
    agent.tool_filter.exempt_servers(own.servers.keys());
    config.servers.extend(own.servers);
}

/// 解析主會話代理：`--agent` 優先於設定 `agent`。
///
/// - `--agent` 指定的名稱不存在 → `Err(...)`（呼叫方以 1 結束，不送請求）。
/// - 設定 `agent` 指定的名稱不存在 → 靜默回 `Ok(None)`。
/// - 未指定 → `Ok(None)`（一般會話，不加任何代理區塊）。
pub fn resolve(
    cli_agent: &Option<String>,
    settings_agent: &Option<String>,
    subagent_manager: &SubagentManager,
) -> Result<Option<SessionAgent>, String> {
    if let Some(name) = cli_agent {
        let at = subagent_manager
            .get_agent_type(name)
            .ok_or_else(|| not_found(name, subagent_manager))?;
        return Ok(Some(SessionAgent::from_agent_type(&at)));
    }
    if let Some(name) = settings_agent {
        if let Some(at) = subagent_manager.get_agent_type(name) {
            return Ok(Some(SessionAgent::from_agent_type(&at)));
        }
        // 設定 `agent` 指定的名稱不存在：靜默忽略，以一般會話執行（CC t21 / AC-035-12）。
    }
    Ok(None)
}

fn not_found(name: &str, subagent_manager: &SubagentManager) -> String {
    let names = subagent_manager.agent_type_names();
    format!(
        "--agent '{}' not found. Available agents: {}",
        name,
        names.join(", ")
    )
}

/// 將已解析的主會話代理套用到 `Agent` 上（系統提示代理名、工具過濾）。
/// 呼叫前須已透過 [`resolve`] 確認代理存在。`-p` 與互動模式共用此函數（NFR-035-04）。
/// 系統提示的取代/保留由 `Agent::system_prompt_parts` 依 `default_agent_type` 與
/// [`agent_replaces_system_prompt`] 決定。
pub fn apply_to_agent(agent: &mut Agent, sa: &SessionAgent) {
    agent.set_default_agent_type(Some(sa.name.clone()));
    // REQ-401：`disallowedTools` 的參數項併入主會話的 deny，子代理也套用。
    let param_rules = crate::subagent::param_deny::rules(sa.disallowed_tools.as_deref());
    if let Some(tool) = agent.tools.get("Agent").and_then(|t| t.as_any().downcast_ref::<crate::tool::AgentTool>()) {
        tool.set_inherited_deny(param_rules.clone());
    }
    agent.settings = crate::subagent::param_deny::with_rules(agent.settings.clone(), &param_rules);
    // tools：依代理定義的 tools（canonical 比對、fs 替換、未知工具警告）由 tool_filter 處理。
    crate::subagent::tool_filter::apply(agent);
    // disallowedTools：從預設工具移除（canonical 比對）。兩者皆給時先套 tools 再移除 disallowedTools。
    if let Some(disallowed) = &sa.disallowed_tools {
        let cd: Vec<String> = disallowed.iter().map(|d| canonical(d)).collect();
        agent.tools.retain(|name, _| !cd.contains(&canonical(name)));
    }
    // SA-035 P2：同一條件也要套用到之後才加入的 MCP 工具（每次請求前 offer_in 會重新加入）。
    agent.tool_filter = crate::subagent::tool_filter::ToolFilter::new(sa.tools.as_deref(), sa.disallowed_tools.as_deref()).keeping(&agent.tool_filter);
}

#[cfg(test)]
mod tests;
