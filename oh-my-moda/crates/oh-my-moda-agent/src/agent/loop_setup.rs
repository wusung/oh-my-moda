//! 建立一次模型請求用的 `AgenticLoop`（REQ-310 裁決 2）：`run_prompts` 與 `/compact` 共用，
//! 確保摘要請求的 system prompt、工具清單與主請求相同（NFR-310-02）。

use super::{Agent, AgenticLoop};
use crate::scratchpad::Scratchpad;

impl Agent {
    pub(crate) async fn new_loop(&self, session_id: &str, scratchpad: &Scratchpad) -> AgenticLoop {
        let tools = self.tools_for_run();
        let system_prompt = self.system_prompt_parts(scratchpad, self.skill_listing(&tools).await);
        let model = self.model_shared_with_subagents();
        self.sync_parent_plan_mode(); // D-313：subagent 沿用父會話當下的權限模式
        let mut loop_ = AgenticLoop::with_system_prompt(model, tools, self.settings.clone(), system_prompt);
        // Share the Agent's PlanModeState so EnterPlanMode/ExitPlanMode writes
        // are observed by the loop's plan-mode short-circuit (FR-203-02/03).
        loop_.plan_mode = self.plan_mode.clone();
        loop_.session_rules = self.session_rules.clone(); // SA-355 c-2a：會話內「不再詢問」規則跨回合
        loop_.mcp = self.mcp.clone();
        // SA-035 第 2 段：主會話代理的 tools／disallowedTools 套用到 MCP 工具（ToolFilter）。
        loop_.tool_filter = self.tool_filter.clone();
        loop_.set_plugin_hooks(self.plugin_hooks()); // SA-348：外掛 hook 與設定檔 hook 同一執行端（new_loop 為唯一建立點）
        loop_.set_session_id(session_id.to_string());
        // REQ-197-08：scratchpad 停用時不注入空路徑。
        if scratchpad.enabled {
            loop_.set_scratchpad_dir(scratchpad.dir.clone());
        }
        // REQ-200: hand the interactive-rendering flag down to the loop.
        loop_.render_tool_events = self.render_tool_events;
        loop_.mid_turn_inbox = self.mid_turn_inbox.clone();
        loop_.suppress_spinner = self.is_subagent;
        loop_.is_subagent = self.is_subagent;
        loop_
    }
}
