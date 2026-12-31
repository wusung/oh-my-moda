//! D-313：subagent 沿用父會話當下的權限模式。
//!
//! 父 agent 每次 `run()` 建 loop 前呼叫 [`Agent::sync_parent_plan_mode`]，把自己的
//! `PlanModeState`（與父會話共用同一份狀態）交給已註冊的 `Agent` 工具；subagent 的
//! `plan_mode` 採用同一份 clone，因此父會話切換後，執行中的 subagent 下一次工具呼叫即用新模式。
//! subagent 不得改變父會話的模式：`EnterPlanMode`／`ExitPlanMode` 不登記在 subagent 的工具中。
//! `AskUserQuestion` 目前也只提供給主會話（SA-187）。

use super::AgentTool;
use crate::agent::Agent;
use crate::plan_mode::PlanModeState;
use oh_my_moda_config::settings::Settings;
use oh_my_moda_model::traits::Model;
use std::sync::Arc;

/// subagent 不得持有的工具。
const MAIN_SESSION_TOOLS: [&str; 3] = ["AskUserQuestion", "EnterPlanMode", "ExitPlanMode"];

impl AgentTool {
    /// 父會話每次 `run()` 同步的權限模式狀態（尚未同步時為 `None`，沿用啟動時的值）。
    pub(crate) fn set_parent_plan_mode(&self, mode: PlanModeState) {
        *self.parent_plan_mode.lock().unwrap() = Some(mode);
    }

    /// 建立 subagent 執行用的 Agent：採用父會話的權限模式，並移除只屬於主會話的工具。
    pub(crate) fn new_subagent(&self, model: Arc<dyn Model>, settings: Arc<Settings>) -> Agent {
        let mut exec_agent = self.new_agent(model, settings);
        if let Some(mode) = self.parent_plan_mode.lock().unwrap().clone() {
            exec_agent.plan_mode = mode;
        }
        exec_agent.strip_main_session_tools(); exec_agent.claude_md.omit_memory(); // SA-178：子代理不帶入 MEMORY.md
        exec_agent
    }
}

impl Agent {
    /// 同步 `Agent` 工具的父權限模式（與 `model_shared_with_subagents` 同時機呼叫）。
    pub(crate) fn sync_parent_plan_mode(&self) {
        if let Some(tool) = self.tools.get("Agent") {
            if let Some(agent_tool) = tool.as_any().downcast_ref::<AgentTool>() {
                agent_tool.set_parent_plan_mode(self.plan_mode.clone());
            }
        }
    }

    /// 移除 subagent 不得持有的工具（`tools` 明列時亦同）。
    pub(crate) fn strip_main_session_tools(&mut self) {
        for name in MAIN_SESSION_TOOLS {
            self.tools_mut().remove(name);
        }
    }
}

#[cfg(test)]
mod tests;
