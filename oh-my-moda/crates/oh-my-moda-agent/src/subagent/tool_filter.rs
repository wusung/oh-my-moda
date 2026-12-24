//! D-084／REQ-035 FR-035-04：依子代理類型的 `tools` 清單限制可用工具。
//!
//! 只從已登記的工具中移除清單外的項目，不重新登記，因此結果是「父層設定允許的
//! 工具」與「類型清單」的交集。被移除的工具若仍被呼叫，由 loop 的未知工具分支回錯。

use crate::agent::Agent;
use oh_my_moda_config::removed_tools::replace_fs;
use oh_my_moda_config::tool_names::{canonical, is_builtin};
use oh_my_moda_config::tool_rules::builtin_fully_denied;
use std::collections::HashSet;
use std::sync::{LazyLock, Mutex};

/// 已警告過的（類型名, 工具名）；同一類型重複委派時只警告一次。
static WARNED: LazyLock<Mutex<HashSet<(String, String)>>> = LazyLock::new(Mutex::default);

/// `listed` 中既不是內建工具、也不在 `registered` 的名稱。內建工具父層沒有提供時不警告。
fn unknown_names<'a>(listed: &'a [String], registered: &HashSet<String>) -> Vec<&'a str> {
    listed.iter().filter(|name| !is_builtin(name) && !registered.contains(&canonical(name))).map(String::as_str).collect()
}

/// 移除裸名 deny 的工具（主會話也看不到，REQ-013），再依 `agent` 目前的類型
/// （`set_default_agent_type`）移除清單外的工具。
/// 清單為空＝不限制。清單非空但沒有任何名稱符合時，子代理沒有工具。
pub(crate) fn apply(agent: &mut Agent) {
    let settings = agent.settings.clone();
    agent.tools.retain(|name, _| !builtin_fully_denied(&settings, name));
    let Some(agent_type) = agent.default_agent_type().and_then(|n| agent.subagent_manager.get_agent_type(n)) else {
        return;
    };
    if agent_type.tools.is_empty() {
        return;
    }
    let listed = replace_fs(&agent_type.tools);
    let registered: HashSet<String> = agent.tools.keys().map(|n| canonical(n)).collect();
    for name in unknown_names(&listed, &registered) {
        let first = WARNED.lock().map_or(true, |mut w| w.insert((agent_type.name.clone(), name.to_string())));
        if first {
            eprintln!("Warning: agent type '{}': unknown tool '{name}' in tools, ignored", agent_type.name);
        }
    }
    let allowed: HashSet<String> = listed.iter().map(|n| canonical(n)).collect();
    agent.tools.retain(|name, _| allowed.contains(&canonical(name)));
}

#[cfg(test)]
mod tests;
