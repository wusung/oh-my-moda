use oh_my_moda_model::traits::{Model, Generation, ToolCall};
use crate::tool::Tool;
use crate::plan_mode::PlanModeState;
use crate::tool::bash::tasks::{self, Status};
mod accepted_program_gate;
mod auto_gate;
mod block_gate;
mod d009_manual_reason;
mod debug_tools;
mod empty_response;
mod events;
mod fallback_exhausted;
pub(crate) use fallback_exhausted::FallbackExhausted;
mod file_gate;
mod generate;
mod interrupted;
mod loop_guard;
mod max_turns;
mod mcp_alias;
mod mcp_refresh;
mod mention_files;
mod merge_args;
mod pre_tool_hook;
mod prompt_answer;
mod protected_paths;
mod rule_decision;
pub use max_turns::{configure_print_mode, DEFAULT_MAX_ITERATIONS_INTERACTIVE, LIMIT_PRECEDENCE};
mod safety_gate;
mod skill_call;
mod streaming;
mod terminal_prompt;
mod tool_call;
mod tool_error;
mod tool_permission;
mod tool_progress;
mod updated_input;
mod user_messages;
pub use user_messages::MidTurnInbox;
use oh_my_moda_config::settings::Settings;
#[cfg(test)] use oh_my_moda_config::settings::{PermissionMode, PermissionPrompts}; // 供測試模組的 `use super::*`
use oh_my_moda_config::env;
use std::collections::HashMap;
use std::sync::Arc;
use std::path::PathBuf;
#[cfg(test)] use serde_json::Value; // 同上
use oh_my_moda_hooks::{Hooks, StopDecision};
use generate::TurnFallback;
#[cfg(test)] use generate::format_fallback_notice;
use loop_guard::LoopGuard;
use tool_permission::ToolPermission;
/// The AgenticLoop struct holds the model and tools and runs the loop.
pub struct AgenticLoop {
    /// The model that the agent uses to generate responses.
    pub model: Arc<dyn Model>,
    /// The tools available to the agent, mapped by name.
    pub tools: HashMap<String, Arc<dyn Tool>>,
    /// MCP servers whose tool lists may change during the session.
    pub mcp: Option<Arc<crate::tool::McpSession>>,
    /// Pending tool call IDs from the last assistant message, to be matched with tool result messages.
    pending_tool_call_ids: Vec<String>,
    /// Application settings
    pub settings: Arc<Settings>,
    /// Mutable plan-mode override shared with EnterPlanMode/ExitPlanMode tools.
    pub plan_mode: PlanModeState,
    /// Hooks manager
    hooks: Hooks,
    /// Optional system prompt to be sent as the first message with role="system"
    system_prompt: Option<String>,
    /// Unique session identifier, sent to hooks as `session_id`.
    session_id: String,
    /// History to inject between the system prompt and the current input (REQ-010).
    pub history: Vec<Generation>,
    /// Optional recorder that appends each new message to the session's
    /// `<session-id>.messages.jsonl` file (REQ-010).
    pub history_recorder: Option<crate::history::HistoryRecorder>,
    /// 同一回合中排在 `prompt` 之前的使用者訊息（D-198）；回合開始時取走。
    pub earlier_prompts: Vec<String>,
    /// 附上訊息以 `@路徑` 引用的檔案。只用於使用者的訊息；子代理的提示由模型產生，不展開。
    pub expand_mentions: bool,
    /// SA-012: optional sink for stream-json events. When set, the loop emits
    /// `assistant` / `user` events (and `stream_event` wrappers when
    /// `include_partial_messages` is set) as it progresses.
    pub event_sink: Option<Box<dyn FnMut(serde_json::Value) + Send + Sync>>,
    /// SA-012: wrap raw model SSE events in `{"type":"stream_event","event":...}`.
    pub include_partial_messages: bool,
    /// SA-012: model name reported in emitted `assistant` events.
    pub event_model: Option<String>,
    /// REQ-200: render tool calls/results and intermediate model text to the
    /// terminal. Set from `Agent::render_tool_events`; interactive sessions
    /// only. Defaults to false so `--print` output stays byte-identical.
    pub render_tool_events: bool,
    /// D-285：子代理的工具結果仍顯示，但不畫動畫列與中間文字（避免覆寫主 session 的 Agent 動畫列）。
    pub suppress_spinner: bool,
    /// REQ-197-06：session scratchpad 絕對路徑（啟用時），傳入 hook stdin
    /// JSON 的 `scratchpad_dir` 欄位與權限豁免判斷。
    pub scratchpad_dir: Option<PathBuf>,
    /// REQ-071: parent_tool_use_id tag for forwarded subagent events.
    pub parent_tool_use_id: Option<String>,
    /// 本回合載入、待下一個請求送出的技能（REQ-291）。
    skill_launches: Vec<crate::tool::skill::SkillLaunch>,
    /// 工具執行期間排入的使用者訊息來源（D-199）；`None` 時不送。
    pub mid_turn_inbox: Option<MidTurnInbox>,
}
impl AgenticLoop {
    /// Create a new AgenticLoop with the given model, tools, and settings.
    pub fn new(
        model: Arc<dyn Model>,
        tools: HashMap<String, Arc<dyn Tool>>,
        settings: Arc<Settings>,
    ) -> Self {
        let mut loop_ = Self::with_system_prompt(model, tools, settings, None);
        loop_.render_tool_events = crate::tool_render::interactive_tty();
        loop_
    }
    /// Create a new AgenticLoop with the given model, tools, settings, and system prompt.
    pub fn with_system_prompt(
        model: Arc<dyn Model>,
        tools: HashMap<String, Arc<dyn Tool>>,
        settings: Arc<Settings>,
        system_prompt: Option<String>,
    ) -> Self {
        let hooks = Hooks::new(settings.as_ref().clone());
        let plan_mode = PlanModeState::new(settings.permissions.mode);
        Self {
            model,
            tools,
            mcp: None,
            settings,
            plan_mode,
            pending_tool_call_ids: Vec::new(),
            hooks,
            system_prompt,
            session_id: uuid::Uuid::new_v4().to_string(),
            history: Vec::new(),
            history_recorder: None,
            earlier_prompts: Vec::new(),
            expand_mentions: false,
            event_sink: None,
            include_partial_messages: false,
            event_model: None,
            render_tool_events: false,
            suppress_spinner: false,
            scratchpad_dir: None,
            parent_tool_use_id: None,
            skill_launches: Vec::new(),
            mid_turn_inbox: None,
        }
    }
    /// REQ-197-06：設定 session scratchpad 絕對路徑。
    pub fn set_scratchpad_dir(&mut self, dir: PathBuf) {
        self.scratchpad_dir = Some(dir);
    }
    /// Override the session id (e.g. CLI-provided id for output events).
    pub fn set_session_id(&mut self, session_id: String) {
        self.session_id = session_id;
    }

    /// 回傳目前 session id，供子代理工具（AgentTool）寫入 tool_progress 事件。
    pub(crate) fn session_id(&self) -> &str {
        &self.session_id
    }
    /// 工具事件與 spinner 是否顯示在終端（互動模式且未被子代理抑制）。
    pub(crate) fn tool_events_visible(&self) -> bool {
        self.render_tool_events && !self.suppress_spinner
    }

    /// Run the agentic loop with the given prompt and optional global tool arguments.
    /// This function will continue to call the model and execute tools until the model returns a final answer.
    /// The `arguments` parameter provides default arguments that are merged into every tool call.
    pub async fn run(&mut self, prompt: String, arguments: Option<serde_json::Value>) -> Result<String, anyhow::Error> {
        // Initialize messages
        let mut messages = Vec::new();

        // Insert system prompt as the first message if present
        if let Some(system_prompt) = &self.system_prompt {
            messages.push(Generation {
        thinking: Vec::new(), usage: None,
                text: system_prompt.clone(),
                tool_calls: Vec::new(),
            });
        }
        self.autocompact_history();
        // REQ-010: inject resumed history between the system prompt and the
        // current user input. The marker (if any) rides along as a system-role
        // generation (see format_messages_for_openai).
        if !self.history.is_empty() {
            messages.extend(std::mem::take(&mut self.history));
        }

        self.start_user_turn(&mut messages, prompt).await?;

        // REQ-196: turn limit (--max-turns > OMMD_MAX_ITERATIONS > mode default)
        // plus no-progress detection via LoopGuard.
        let mut guard = LoopGuard::new();
        let mut turn: u32 = 0;
        // Number of times a Stop hook has blocked the session end. Handoff caps this at 2.
        let mut stop_blocks: u32 = 0;
        // REQ-174：turn 範圍的 fallback 狀態；每次 run/run_streaming 重建（FR-174-08）。
        let mut turn_fallback = TurnFallback::default();
        loop {
            // REQ-196：達上限 → wrap-up（計入上限）後以 error_max_turns 結束。
            turn += 1;
            if guard.limit_reached(turn) {
                return Err(self.stop_at_turn_limit(&mut messages, &mut turn_fallback, &guard, turn).await);
            }
            // SA-191：將到期/停止的背景任務訊息以 user 訊息注入下一次模型請求（lead 督導 A）。
            self.inject_stopped_background_messages(&mut messages);
            // Format messages for the model API
            let formatted_prompt = self.next_request(&mut messages);
            let tool_definitions = debug_tools::announce(self.refreshed_tool_definitions().await);

            // Generate a response from the model with tool definitions.
            // An event sink registered via SA-012 streams raw model SSE events
            // (wrapped as `stream_event` when enabled); REQ-174 wraps the call
            // in the fallback-model chain (5xx-only switching).
            let model_spinner =
                crate::tool_render::Spinner::start(self.render_tool_events && !self.suppress_spinner, crate::tool_render::THINKING_LABEL);
            let gen_result = self
                .generate_with_fallback(&formatted_prompt, &tool_definitions, &mut turn_fallback)
                .await;
            if let Some(spinner) = model_spinner {
                spinner.stop().await;
            }
            let generation = empty_response::reject_empty(gen_result?)?;
            self.emit_assistant_event(&generation);

            // FR-200-03: intermediate model text in a tool-calling turn is
            // shown in place (REQ-154 block format), in time order.
            if self.render_tool_events && !self.suppress_spinner && !generation.text.is_empty()
                && !generation.tool_calls.is_empty()
            {
                crate::tool_render::render_assistant_text(&generation.text);
            }

            // If the model returned tool calls, we execute them and add the results to the messages.
            if !generation.tool_calls.is_empty() {
                // Add the assistant's message with tool calls
                self.record_assistant_tool_calls(&mut messages, &generation);
                self.pending_tool_call_ids = generation.tool_calls.iter().map(|tc| tc.id.clone()).collect();

                let mut tool_results = Vec::new();
                for tool_call in generation.tool_calls {
                    let tool_call_id = self.pending_tool_call_ids.remove(0);
                    let (result_string, is_error) = match self.process_tool_call(
                        &tool_call,
                        None,
                        arguments.as_ref(),
                        &mut guard,
                        &mut tool_results,
                        self.render_tool_events,
                    ).await {
                        Ok(result) => result,
                        Err(e) => return Err(self.stop_after_tool_error(e, &tool_call_id, &mut messages, &mut turn_fallback, &guard, turn).await),
                    };
                    self.push_tool_result(&mut messages, &tool_call_id.clone(), result_string, is_error);
                }
                self.push_mid_turn_messages(&mut messages);
            } else {
                // No tool calls, we assume the model has returned a final answer.
                if self.handle_stop_hook(&generation, &mut messages, &mut stop_blocks, turn).await? {
                    continue;
                }
                self.record_assistant(&generation);
                return Ok(generation.text);
            }
        }
    }

    /// SA-191：將到期/停止的背景任務以 user 訊息注入下一次模型請求（lead 督導 A）。
    /// 只注入 starter 等於目前啟動者的項目（lead 督導 A-4）。
    fn inject_stopped_background_messages(&mut self, messages: &mut Vec<Generation>) {
        let current = tasks::current_starter();
        for entry in tasks::list() {
            if entry.starter != current {
                continue;
            }
            if matches!(entry.status, Status::Stopped) && !entry.notified {
                let desc = entry
                    .description
                    .as_deref()
                    .unwrap_or_else(|| entry.command.lines().next().unwrap_or(""));
                let text = match &entry.stop_reason {
                    Some(reason) => reason.message(&desc),
                    None => format!("Background command \"{desc}\" was stopped"),
                };
                messages.push(Generation {
                    thinking: Vec::new(),
                    usage: None,
                    text,
                    tool_calls: Vec::new(),
                });
                tasks::mark_notified(&entry.task_id);
            }
        }
    }

    /// 執行 Stop hook；若阻擋（Block）則將原因寫入 messages 並繼續下一輪，
    /// 最多阻擋 2 次後強制停止（Handoff 上限）。回傳 true 表示應 continue。
    async fn handle_stop_hook(
        &mut self,
        generation: &Generation,
        messages: &mut Vec<Generation>,
        stop_blocks: &mut u32,
        _turn: u32,
    ) -> Result<bool, anyhow::Error> {
        let _hook_cwd = crate::exec_cwd::current()
            .map(|p| p.to_string_lossy().into_owned())
            .unwrap_or_default();
        match self
            .hooks
            .run_stop(&self.session_id, &_hook_cwd, self.scratchpad_dir.as_deref())
            .await
        {
            StopDecision::Block(reason) => {
                if *stop_blocks >= 2 {
                    eprintln!(
                        "warning: Stop hook blocked the stop {} times (limit 2); forcing stop",
                        *stop_blocks + 1
                    );
                    return Ok(false);
                }
                *stop_blocks += 1;
                messages.push(Generation {
                    thinking: Vec::new(),
                    usage: None,
                    text: reason,
                    tool_calls: Vec::new(),
                });
                Ok(true)
            }
            StopDecision::Allow => Ok(false),
        }
    }
}
#[cfg(test)]
mod tests;
mod mcp_permission;
#[cfg(test)]
mod permission_deny_instead_of_prompting_tests;
