//! D-084／REQ-035 FR-035-04：依子代理類型的 `tools` 清單限制可用工具。
//!
//! 只從已登記的工具中移除清單外的項目，不重新登記，因此結果是「父層設定允許的
//! 工具」與「類型清單」的交集。被移除的工具若仍被呼叫，由 loop 的未知工具分支回錯。

use crate::agent::{Agent, get_tools_by_names};
use crate::tool::McpSession;
use oh_my_moda_config::removed_tools::replace_fs;
use oh_my_moda_config::mcp_names::normalize;
use oh_my_moda_config::tool_names::{canonical, is_builtin};
use oh_my_moda_config::tool_rules::builtin_fully_denied;
use std::collections::HashSet;
use std::sync::{LazyLock, Mutex};

/// 已警告過的（類型名, 工具名）；同一類型重複委派時只警告一次。
static WARNED: LazyLock<Mutex<HashSet<(String, String)>>> = LazyLock::new(Mutex::default);

/// 工具名稱清單；`mcp__<伺服器>` 代表該伺服器的全部工具（FR-332-23）。
#[derive(Clone, Debug, Default)]
struct Names {
    exact: HashSet<String>,
    /// `mcp__<正規化伺服器名>__`；工具名稱小寫以任一項開頭即屬該伺服器。
    /// `mcp__se` 產生的前綴是 `mcp__se__`，不會符合 `mcp__ses__ping`。
    servers: Vec<String>,
}

impl Names {
    /// 從一張工具清單建立（`fs` 先由 `replace_fs` 換算）。
    fn from_list(tools: &[String]) -> Self {
        let mut exact = HashSet::new();
        let mut servers = Vec::new();
        for name in replace_fs(tools) {
            let c = canonical(&name);
            exact.insert(c.clone());
            if c.starts_with("mcp__") {
                servers.push(format!("{}__", normalize(&c)));
            }
        }
        Self { exact, servers }
    }

    /// 名稱是否在這張清單內：`exact` 命中（canonical 比對），或工具名稱小寫
    /// 以某 `mcp__<伺服器>__` 前綴開頭。（禁用清單也用此判斷。）
    fn contains(&self, tool: &str) -> bool {
        if self.exact.contains(&canonical(tool)) {
            return true;
        }
        let t = tool.to_ascii_lowercase();
        self.servers.iter().any(|prefix| t.starts_with(prefix.as_str()))
    }
}

/// `listed` 中既不是內建工具、也不在 `registered` 的名稱。內建工具父層沒有提供時不警告。
/// `is_mcp_configured` 為真的 MCP 工具名（伺服器已設定、可能仍在連線中）不警告（REQ-319 FR-319-18）。
fn unknown_names<'a>(
    listed: &'a [String],
    registered: &HashSet<String>,
    is_mcp_configured: impl Fn(&str) -> bool,
) -> Vec<&'a str> {
    listed
        .iter()
        .filter(|name| !is_builtin(name) && !registered.contains(&canonical(name)) && !is_mcp_configured(name))
        .map(String::as_str)
        .collect()
}

/// 移除裸名 deny 的工具（主會話也看不到，REQ-013），再依 `agent` 目前的類型
/// （`set_default_agent_type`）移除清單外的工具。
/// 清單為空＝不限制；`disallowedTools` 在空 `tools` 時也必須生效。
pub(crate) fn apply(agent: &mut Agent) {
    let mcp = agent.mcp.clone();
    apply_with(agent, mcp.as_deref());
}

/// 同 [`apply`]，MCP 伺服器的設定由 `mcp` 提供：子代理刻意不設定 `agent.mcp`，
/// 要傳父會話的，才認得已設定但仍在連線中的伺服器（FR-319-18）。
pub(crate) fn apply_with(agent: &mut Agent, mcp: Option<&McpSession>) {
    let settings = agent.settings.clone();
    agent.tools.retain(|name, _| !builtin_fully_denied(&settings, name));
    let Some(agent_type) = agent.default_agent_type().and_then(|n| agent.subagent_manager.get_agent_type(n)) else {
        return;
    };
    let listed = without_agent_types(&replace_fs(&agent_type.tools));
    let registered: HashSet<String> = agent.tools.keys().map(|n| canonical(n)).collect();
    let is_mcp_configured = |name: &str| {
        mcp.is_some_and(|m| m.is_configured_tool_name(name) || m.is_configured_server_prefix(name))
    };
    let filter = ToolFilter::new(Some(&without_agent_types(&agent_type.tools)), agent_type.disallowed_tools.as_deref())
        .keeping(&agent.tool_filter);
    for name in unknown_names(&listed, &registered, is_mcp_configured) {
        let first = WARNED.lock().map_or(true, |mut w| w.insert((agent_type.name.clone(), name.to_string())));
        if first {
            oh_my_moda_config::terminal_output::print(|| eprintln!("Warning: agent type '{}': unknown tool '{name}' in tools, ignored", agent_type.name));
        }
    }
    filter.retain(&mut agent.tools);
    // 類型清單中明確點名但不在預設工具內的內建工具（例如未預設註冊的 todowrite），
    // 以名稱實例化後加入。預設會話仍只拿四工具；僅子代理類型點名時才取得 todowrite。
    for name in &listed {
        let c = canonical(name);
        if agent.tools.contains_key(&c) {
            continue;
        }
        // settings.tools 若為白名單，不得以名稱把不在名單裡的工具加回來。
        if let Some(explicit) = &agent.settings.tools {
            if !explicit.iter().any(|n| canonical(n) == c) {
                continue;
            }
        }
        // 已被父層裸名 deny 的工具不得在此復活（否則被排除的內建工具會回來）。
        if builtin_fully_denied(&agent.settings, &c) {
            continue;
        }
        for tool in get_tools_by_names(
            &[name.clone()],
            agent.subagent_manager.clone(),
            agent.settings.clone(),
            &agent.plan_mode,
        ) {
            agent.tools.insert(tool.name().to_string(), tool);
        }
    }
}

/// 主會話代理的工具條件（SA-035 P2）：`tools` 允許清單與 `disallowedTools` 禁用清單，
/// 以 canonical 名稱比對，內建工具與 MCP 工具共用同一條件。
/// 只存在主會話的 `Agent` 與其 `AgenticLoop`；`McpSession` 與子代理不受影響。
#[derive(Clone, Debug, Default)]
pub(crate) struct ToolFilter {
    /// `None` 不限制；`Some` 只允許此集合（`mcp__<伺服器>` 代表該伺服器全部工具，canonical 比對）。
    allow: Option<Names>,
    deny: Names,
    /// 主會話代理自己的內嵌 MCP 伺服器：不受 `allow` 限制，仍受 `deny` 限制（FR-332-22）。
    exempt: Names,
}

impl ToolFilter {
    /// `tools` 為空清單或缺席＝不限制（與 [`apply`] 一致）；`disallowed` 缺席＝不禁用。
    /// `disallowed` 在空 `tools` 時也生效。
    pub(crate) fn new(tools: Option<&[String]>, disallowed: Option<&[String]>) -> Self {
        let allow = tools.filter(|t| !t.is_empty()).map(|t| Names::from_list(t));
        let deny = Names::from_list(disallowed.unwrap_or_default());
        Self { allow, deny, exempt: Names::default() }
    }

    /// 登記不受 `tools` 限制的 MCP 伺服器。
    pub(crate) fn exempt_servers<'a>(&mut self, names: impl Iterator<Item = &'a String>) {
        self.exempt.servers = names.map(|n| format!("mcp__{}__", normalize(n).to_ascii_lowercase())).collect();
    }

    /// 沿用 `other` 登記的伺服器。
    pub(crate) fn keeping(mut self, other: &ToolFilter) -> Self {
        self.exempt = other.exempt.clone();
        self
    }

    pub(crate) fn allows(&self, name: &str) -> bool {
        if name == crate::tool::structured_output::STRUCTURED_OUTPUT_TOOL_NAME {
            return true; // `--json-schema` 的結果出口，不是代理的能力（REQ-019 FR-019-03）
        }
        self.allow.as_ref().map_or(true, |a| a.contains(name) || self.exempt.contains(name)) && !self.deny.contains(name)
    }

    /// 移除 `tools` 中不被允許的項目（內建與 MCP 皆適用）。
    pub(crate) fn retain(&self, tools: &mut std::collections::HashMap<String, std::sync::Arc<dyn crate::tool::Tool>>) {
        tools.retain(|name, _| self.allows(name));
    }
}

/// REQ-332 AC-332-07（B3）：`tools` 非空，且套用 `tools` 與 `disallowedTools` 之後沒有任何可用的工具。
/// `usable` 判定名稱是否為可用的內建或 MCP 工具。`tools` 為空不在此判定（空清單＝全部工具，另案）。
pub(crate) fn no_usable_tools(
    tools: &[String],
    disallowed: Option<&[String]>,
    usable: impl Fn(&str) -> bool,
) -> bool {
    if tools.is_empty() {
        return false;
    }
    let tools = without_agent_types(tools);
    let filter = ToolFilter::new(Some(&tools), disallowed);
    !replace_fs(&tools).iter().any(|n| filter.allows(n) && usable(n))
}

/// 子代理中忽略括弧清單：把去空白、不分大小寫以 `agent(` 或 `task(` 開頭且以
/// `)` 結尾的項目換成 `Agent`，其餘原樣。`disallowedTools` 不改；主會話不改
///（`session_agent.rs` 直接用 `ToolFilter::new`），否則 `--agent` 主會話的
/// `Agent(x)` 會變成不受限制。
fn without_agent_types(tools: &[String]) -> Vec<String> {
    tools
        .iter()
        .map(|t| {
            let trimmed = t.trim();
            let lower = trimmed.to_ascii_lowercase();
            if (lower.starts_with("agent(") || lower.starts_with("task(")) && lower.ends_with(')')
            {
                "Agent".to_string()
            } else {
                t.clone()
            }
        })
        .collect()
}

impl Agent {
    /// 主會話目前是否允許此工具（內建或 MCP；供 CLI 的 `init_tool_names` 使用）。
    pub fn tool_allowed(&self, name: &str) -> bool {
        self.tool_filter.allows(name)
    }
}

#[cfg(test)]
mod tests;
