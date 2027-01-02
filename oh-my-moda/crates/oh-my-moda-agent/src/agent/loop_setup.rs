//! 建立一次模型請求用的 `AgenticLoop`（REQ-310 裁決 2）：`run_prompts` 與 `/compact` 共用，
//! 確保摘要請求的 system prompt、工具清單與主請求相同（NFR-310-02）。

use super::system_prompt_parts::{read_claude_md, SystemPromptSource};
use super::{Agent, AgenticLoop};
use crate::scratchpad::Scratchpad;
use crate::tool::{ExitPlanMode, Tool};
use oh_my_moda_config::settings::HookMatcher;
use std::collections::HashMap;
use std::sync::Arc;

impl Agent {
    /// 目前 `default_agent_type` 對應代理定義的 hook 群組；沒有時為空（SA-392）。
    pub fn agent_hooks(&self) -> Vec<(String, HookMatcher)> {
        self.default_agent_type()
            .and_then(|name| self.subagent_manager.get_agent_type(name))
            .map(|t| t.hooks.groups.clone())
            .unwrap_or_default()
    }

    /// 已綁定會話時，計畫檔以會話 ID 命名，閘門與 `ExitPlanMode` 看到同一個 ID。
    /// 未綁定時（`--no-session-persistence`）沿用工具自己的固定 ID，不隨回合改變。
    fn bind_plan_files(&self, tools: &mut HashMap<String, Arc<dyn Tool>>) {
        let Some(id) = self.session_id else { return };
        let plan = tools.get("ExitPlanMode").and_then(|t| t.as_any().downcast_ref::<ExitPlanMode>());
        if let Some(bound) = plan.map(|tool| tool.bound(&id.to_string())) {
            tools.insert("ExitPlanMode".to_string(), Arc::new(bound));
        }
    }

    pub(crate) async fn new_loop(&self, session_id: &str, scratchpad: &Scratchpad) -> AgenticLoop {
        let mut tools = self.tools_for_run();
        self.bind_plan_files(&mut tools);
        let skill_listing = self.skill_listing(&tools).await;
        let parts = self.system_prompt_parts(scratchpad, skill_listing, Some(self.prompt_probe().await));
        let claude_md = self.claude_md.clone();
        let claude_md_block = read_claude_md(&claude_md);
        let claude_md_text = claude_md_block.as_deref();
        let system_prompt = parts.render(claude_md_text);
        // FR-030-07：取代時 CLAUDE.md 與動態段落改放第一則使用者訊息，每次請求插入。
        let context_reminder = parts.render_reminder(claude_md_text);
        let model = self.model_shared_with_subagents();
        self.sync_parent_plan_mode(); // D-313：subagent 沿用父會話當下的權限模式
        let mut loop_ = AgenticLoop::with_system_prompt(model, tools, self.settings.clone(), system_prompt);
        loop_.context_reminder = context_reminder;
        // 保留分段，壓縮後重新載入指示檔時只換中間那段（REQ-310 裁決 12）。
        loop_.system_prompt_source = Some(SystemPromptSource { parts, claude_md, bare: self.bare });
        // Share the Agent's PlanModeState so EnterPlanMode/ExitPlanMode writes
        // are observed by the loop's plan-mode short-circuit (FR-203-02/03).
        loop_.plan_mode = self.plan_mode.clone();
        loop_.session_rules = self.session_rules.clone(); // SA-355 c-2a：會話內「不再詢問」規則跨回合
        if !self.is_subagent {
            self.session_rules.asks.begin_turn(); // SA-336：本回合的沙箱命令可以登記要詢問的主機
        }
        loop_.mcp = self.mcp.clone();
        // SA-035 第 2 段：主會話代理的 tools／disallowedTools 套用到 MCP 工具（ToolFilter）。
        loop_.tool_filter = self.tool_filter.clone();
        loop_.set_plugin_hooks(self.plugin_hooks()); // SA-348：外掛 hook 與設定檔 hook 同一執行端（new_loop 為唯一建立點）
        loop_.set_agent_hooks(self.agent_hooks()); // SA-392：代理定義的 hooks 與設定檔／外掛 hook 同一執行端
        loop_.set_session_id(session_id.to_string());
        // REQ-197-08：scratchpad 停用時不注入空路徑。
        if scratchpad.enabled {
            loop_.set_scratchpad_dir(scratchpad.dir.clone());
        }
        // REQ-200: hand the interactive-rendering flag down to the loop.
        loop_.render_tool_events = self.render_tool_events;
        loop_.mid_turn_inbox = self.prompt_inputs.inbox.clone();
        loop_.suppress_spinner = self.is_subagent;
        loop_.is_subagent = self.is_subagent;
        loop_.agent_type = self.default_agent_type.clone();
        loop_.max_turns = self.max_turns; // SA-381 裁決 7：代理定義的 maxTurns
        loop_
    }
}
