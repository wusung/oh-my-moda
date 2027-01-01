//! agent 定義與 `--agent` 的 `disallowedTools` 參數規則（REQ-401 FR-401-08）併入該代理的 `deny`。
//! 整個工具的禁用仍由 [`super::tool_filter`] 處理。

use crate::subagent::SubagentManager;
use oh_my_moda_config::permission_rules::param::is_param_rule;
use oh_my_moda_config::settings::Settings;
use std::sync::Arc;

/// `disallowedTools` 中的參數規則。
pub(crate) fn rules(disallowed: Option<&[String]>) -> Vec<String> {
    disallowed.unwrap_or_default().iter().filter(|r| is_param_rule(r)).cloned().collect()
}

/// `settings` 的 `deny` 加上 `rules`；沒有規則時原樣回傳。
/// 須在建立子代理之前套用，巢狀子代理才拿得到。
pub(crate) fn with_rules(settings: Arc<Settings>, rules: &[String]) -> Arc<Settings> {
    if rules.is_empty() {
        return settings;
    }
    let mut copy = (*settings).clone();
    copy.permissions.deny.extend_from_slice(rules);
    Arc::new(copy)
}

/// 依代理類型 `name` 的定義套用 [`with_rules`]。
pub(crate) fn for_type(settings: Arc<Settings>, manager: &SubagentManager, name: &str) -> Arc<Settings> {
    let agent_type = manager.get_agent_type(name);
    with_rules(settings, &rules(agent_type.as_ref().and_then(|t| t.disallowed_tools.as_deref())))
}

#[cfg(test)]
mod tests;
