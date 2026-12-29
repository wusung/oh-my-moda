//! Agent 工具的代理清單與 `Agent(<名稱>)` deny 規則（REQ-332 FR-332-09、10；B1、B5）。
//!
//! schema 的 `subagent_type` 列舉與說明文字共用 [`visible`]；被 deny 的代理兩者都不列。

use crate::subagent::files::clean;
use crate::subagent::{AgentType, SubagentManager};
use oh_my_moda_config::permission_rules::deny_rule_violation;

/// 名稱被 `Agent(<名稱>)`（或不帶內容的 `Agent`）deny 規則擋下時，回傳該規則原文（B5）。
pub(crate) fn denied_by(deny: &[String], name: &str) -> Option<String> {
    deny_rule_violation(deny, "Agent", Some(name))
}

/// 登記中、未被 deny 的代理，依名稱排序。
pub(crate) fn visible(manager: &SubagentManager, deny: &[String]) -> Vec<AgentType> {
    let mut types: Vec<AgentType> = manager
        .list_agent_types()
        .into_iter()
        .filter(|t| denied_by(deny, &t.name).is_none())
        .collect();
    types.sort_by(|a, b| a.name.cmp(&b.name));
    types
}

/// B1 清單：`- <名稱>: <說明> (Tools: …)`。名稱與說明經 [`clean`]，說明只取文字。
pub(crate) fn list_text(types: &[AgentType]) -> String {
    types
        .iter()
        .map(|t| format!("- {}: {} (Tools: {})", clean(&t.name), clean(&t.description), tools_text(t)))
        .collect::<Vec<_>>()
        .join("\n")
}

/// `tools` 有值列出；否則 `disallowedTools` 有值為 `All tools except …`；都沒有為 `All tools`。
fn tools_text(t: &AgentType) -> String {
    if !t.tools.is_empty() {
        return t.tools.iter().map(|n| clean(n)).collect::<Vec<_>>().join(", ");
    }
    match t.disallowed_tools.as_deref().filter(|d| !d.is_empty()) {
        Some(d) => format!(
            "All tools except {}",
            d.iter().map(|n| clean(n)).collect::<Vec<_>>().join(", ")
        ),
        None => "All tools".to_string(),
    }
}

#[cfg(test)]
mod tests;
