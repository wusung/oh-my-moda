//! 代理檔的 `permissionMode` 套用到子代理執行時的權限模式（REQ-332 AC-332-08/09）。
//! 供 `tool/agent.rs` 的 `invoke` 與 `agent.rs::build_exec_agent` 共同呼叫。
//! 只改模式，不改 deny 規則、`--permission-prompts`、會話規則。

use crate::agent::Agent;
use crate::plan_mode::PlanModeState;
use crate::subagent::AgentType;
use oh_my_moda_config::settings::{PermissionMode, Settings};

/// 將代理檔的 `permission_mode` 套用到執行用的 `Agent`。
/// - `auto` 無法使用時（`settings.disable_auto_gate.enabled`）：不加覆寫，沿用主會話模式。
/// - `bypassPermissions` 已在轉換時轉為 `None`，此處不會收到。
/// 共用同一 `inner`（`with_override`），因此父會話切換後，子代理下一次 `get()` 即跟著變（D-313）。
pub fn apply_permission_mode(agent: &mut Agent, agent_type: &AgentType, settings: &Settings) {
    let Some(mode) = agent_type.permission_mode else { return };
    // 裁決 4：auto 無法使用時不套用，不可只靠 permission_gate::apply_gate（其降級結果
    // 不一定等於主會話的模式）。
    if mode == PermissionMode::Auto && settings.disable_auto_gate.enabled {
        return;
    }
    agent.plan_mode = agent.plan_mode.with_override(mode);
}

#[cfg(test)]
mod tests;
