//! D-037：subagent 沿用父 agent 的 model。
//!
//! 對標 Claude Code：Agent 工具未指定 `model` 時 subagent 繼承主對話的 model。
//! 父 agent 每次 `run()` 建 loop 前呼叫 [`Agent::model_shared_with_subagents`]，
//! 把當下的 model（含互動 `/model` 切換後的值）交給已註冊的 `Agent` 工具；
//! subagent 本身也是 `Agent::run`，巢狀 subagent 依同一路徑繼承。

use super::AgentTool;
use crate::agent::Agent;
use oh_my_moda_model::traits::Model;
use std::sync::Arc;

impl Agent {
    /// 同步 `Agent` 工具的 subagent model 與「不再詢問」規則（SA-355 c-2a），回傳本次 loop 要用的 model。
    pub(crate) fn model_shared_with_subagents(&self) -> Arc<dyn Model> {
        if let Some(tool) = self.tools.get("Agent") {
            if let Some(agent_tool) = tool.as_any().downcast_ref::<AgentTool>() {
                agent_tool.set_model(self.model.clone());
                agent_tool.set_session_rules(self.rules_for_subagents());
            }
        }
        self.model.clone()
    }
}

#[cfg(test)]
mod tests;
