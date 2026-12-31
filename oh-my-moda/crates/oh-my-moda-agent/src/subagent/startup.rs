//! 子代理啟動時共用的設定（REQ-332）：權限模式、`max_turns`、指示檔範圍。
//!
//! 供 `tool/agent.rs` 的 `build_exec_subagent` 與 `agent.rs` 的 `build_exec_agent`
//! 呼叫，把子代理共用的設定集中在這裡。

use crate::agent::Agent;
use crate::subagent::AgentType;
use oh_my_moda_config::settings::Settings;

/// 子代理載入哪些指示檔（REQ-332 FR-332-16）。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Instructions {
    /// 載入所有層的指示檔（managed、使用者、專案、local）。
    #[default]
    All,
    /// 僅載入 managed 的 `claudeMd`（`omitClaudeMd: true`）。
    ManagedOnly,
    /// 不載入任何指示檔。
    None,
}

/// 把子代理共用的設定集中在這裡：權限模式、`max_turns`、指示檔範圍。
/// 順序不變：先 `new_subagent`（或 `Agent::new`），再呼叫本函式。
/// 內建的 `explorer`、`plan` 視為 `Instructions::None`，不載入 AGENTS.md。
pub(crate) fn apply(agent: &mut Agent, def: &AgentType, settings: &Settings) {
    crate::subagent::agent_mode::apply_permission_mode(agent, def, settings);
    agent.max_turns = def.max_turns;
    let scope = if def.is_builtin && (def.name == "explorer" || def.name == "plan") {
        Instructions::None
    } else {
        def.instructions
    };
    crate::agent::claude_md_load::restrict(&agent.claude_md, scope, agent.bare, settings);
}

#[cfg(test)]
mod tests;
