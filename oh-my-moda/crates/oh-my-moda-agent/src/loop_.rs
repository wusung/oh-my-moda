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
mod auto_compact;
mod compact_request;
mod claude_md_reload;
mod generate;
mod interrupted;
mod loop_guard;
mod max_turns;
mod mcp_alias;
mod mcp_refresh;
mod mention_files;
mod merge_args;
mod preserved;
mod plan_gate;
mod pre_tool_hook;
mod prompt_answer;
mod protected_paths;
mod offers;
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
use crate::history::HistoryEntry;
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
    /// 主會話代理的工具條件（SA-035 P2）：每次請求前 `offer_in` 之後套用。
    pub(crate) tool_filter: crate::subagent::tool_filter::ToolFilter,
    /// Pending tool call IDs from the last assistant message, to be matched with tool result messages.
    pending_tool_call_ids: Vec<String>,
    /// Application settings
    pub settings: Arc<Settings>,
    /// Mutable plan-mode override shared with EnterPlanMode/ExitPlanMode tools.
    pub plan_mode: PlanModeState,
    /// 本次會話內「不再詢問」產生的規則（SA-355 c-2a）。
    pub session_rules: crate::session_rules::SessionRules,
    /// 子代理的回合：不提供「不再詢問」的第 2 項（SA-355 c-2a）。
    pub is_subagent: bool,
    /// Hooks manager
    hooks: Hooks,
    /// Optional system prompt to be sent as the first message with role="system"
    system_prompt: Option<String>,
    /// 系統提示的分段來源（REQ-310 裁決 12）；`None` 時不能重新載入指示檔。
    pub(crate) system_prompt_source: Option<crate::agent::system_prompt_parts::SystemPromptSource>,
    /// REQ-310：本回合的自動壓縮狀態（反覆壓縮計數）；每回合開始時重設。
    pub(crate) auto_turn: auto_compact::AutoCompactTurn,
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
    /// 核准時附加的說明，待該批工具結果全部加入後再合併成一則使用者訊息（SA-355 commit 2）。
    pub(crate) pending_amend: std::sync::Mutex<Vec<String>>,
    /// 代理定義的 `maxTurns`：子代理上限取 min(既有上限, maxTurns)（SA-381 裁決 7）。
    pub max_turns: Option<u32>,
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
            tool_filter: Default::default(),
            settings,
            plan_mode,
            session_rules: crate::session_rules::SessionRules::default(),
            is_subagent: false,
            pending_tool_call_ids: Vec::new(),
            hooks,
            system_prompt,
            system_prompt_source: None,
            auto_turn: Default::default(),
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
            pending_amend: std::sync::Mutex::new(Vec::new()),
            max_turns: None,
        }
    }
    /// REQ-197-06：設定 session scratchpad 絕對路徑。
    pub fn set_scratchpad_dir(&mut self, dir: PathBuf) {
        self.scratchpad_dir = Some(dir);
    }
    /// 設定本回合可執行的外掛 hook（SA-348）；與設定檔 hook 共用 `Hooks` 的執行端。
    pub fn set_plugin_hooks(&mut self, plugins: Vec<oh_my_moda_hooks::PluginHooks>) {
        self.hooks.set_plugins(plugins);
    }

    /// Override the session id (e.g. CLI-provided id for output events).
    pub fn set_session_id(&mut self, session_id: String) {
        self.session_id = session_id;
    }

    /// 回傳目前 session id，供子代理工具（AgentTool）寫入 tool_progress 事件。
    pub(crate) fn session_id(&self) -> &str {
        &self.session_id
    }

    /// 使用者最近最多 5 則訊息的文字（資料，非指令），供分類器 prompt 使用。
    /// 從 history_recorder 的快照中找最近的 `HistoryEntry::User`，依時間順序排列；
    /// 超過 5 則時保留最新的、捨較舊的。無記錄時回傳空 vec。
    /// 不包含工具結果與助手文字（工具結果可能含有外部的惡意指示）。
    pub(crate) fn recent_user_context(&self) -> Vec<String> {
        let Some(recorder) = &self.history_recorder else { return Vec::new() };
        let mut texts: Vec<String> = recorder
            .snapshot()
            .into_iter()
            .filter_map(|e| match e {
                HistoryEntry::User { text } => Some(text),
                _ => None,
            })
            .collect();
        // 依時間順序（舊→新）；超過 5 則時捨棄較舊的、保留最新的 5 則。
        if texts.len() > 5 {
            let drop = texts.len() - 5;
            texts.drain(..drop);
        }
        texts
    }
    /// 工具事件與 spinner 是否顯示在終端（互動模式且未被子代理抑制）。
    pub(crate) fn tool_events_visible(&self) -> bool {
        self.render_tool_events && !self.suppress_spinner
    }

    /// Run the agentic loop with the given prompt and optional global tool arguments.
    /// This function will continue to call the model and execute tools until the model returns a final answer.
    /// The `arguments` parameter provides default arguments that are merged into every tool call.
    pub async fn run(&mut self, prompt: String, arguments: Option<serde_json::Value>) -> Result<String, anyhow::Error> {
        let mut messages = Vec::new();
        self.initialize_messages(&mut messages);

        self.compact_turn_start(&mut messages, &prompt).await?;
        self.start_user_turn(&mut messages, prompt).await?;

        // REQ-196: turn limit (--max-turns > OMMD_MAX_ITERATIONS > mode default)
        // plus no-progress detection via LoopGuard.
        let mut guard = LoopGuard::new(self.max_turns);
        let mut turn: u32 = 0;
        // Number of times a Stop hook has blocked the session end. Handoff caps this at 2.
        let mut stop_blocks: u32 = 0;
        // FR-168-28：文字-only 斷線後自動續寫次數（-p、subagent，每回合最多 3 次）。
        let mut text_continues: u32 = 0;
        // REQ-174：turn 範圍的 fallback 狀態；每次 run/run_streaming 重建（FR-174-08）。
        let mut turn_fallback = TurnFallback::default();
        loop {
            // REQ-196：達上限 → wrap-up（計入上限）後以 error_max_turns 結束。
            turn += 1;
            self.pending_amend.lock().unwrap().clear(); // SA-355 commit 2：新回合不攜帶舊說明
            if guard.limit_reached(turn) {
                return Err(self.stop_at_turn_limit(&mut messages, &mut turn_fallback, &guard, turn).await);
            }
            // SA-191：將到期/停止的背景任務訊息以 user 訊息注入下一次模型請求（lead 督導 A）。
            self.inject_stopped_background_messages(&mut messages);
            // Format messages for the model API
            let formatted_prompt = self.next_request(&mut messages);
            let tool_definitions = debug_tools::announce(self.refreshed_tool_definitions().await);
            let gen_result = self.generate_with_spinner(
                self.render_tool_events && !self.suppress_spinner,
                &formatted_prompt,
                &tool_definitions,
                &mut turn_fallback,
            ).await;
            let (generation, notice) = self.generate_with_preserved(gen_result)?;
            if generation.tool_calls.is_empty() && !generation.text.trim().is_empty() {
                if let Some(notice) = notice {
                    match self.handle_text_only_preserved(&generation, notice, &mut messages, &mut text_continues)? {
                        Some(text) => return Ok(text),
                        None => continue,
                    }
                }
            }

            // 有工具時顯示斷線通知（互動模式 eprintln，不寫進對話歷史、不影響 -p stdout）。
            self.show_preserved_notice(notice, self.tool_events_visible());

            // FR-200-03: intermediate model text in a tool-calling turn is
            // shown in place (REQ-154 block format), in time order.
            if self.render_tool_events && !self.suppress_spinner && !generation.text.is_empty()
                && !generation.tool_calls.is_empty()
            {
                crate::tool_render::render_assistant_text(&generation.text);
            }

            // If the model returned tool calls, we execute them and add the results to the messages.
            if !generation.tool_calls.is_empty() {
                // FR-168-28：斷線保留的已完成工具會在此執行（恰好 1 次，未完成的不執行）。
                // 通知已於上方 show_preserved_notice 統一顯示，不寫進對話歷史、不影響 -p stdout。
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
                // SA-355 commit 2：核准附加說明合併成一則使用者訊息，接在全部工具結果之後，不插在中間。
                self.flush_pending_amend(&mut messages);
                self.compact_mid_turn(&mut messages).await?;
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

    /// SA-355 commit 2：把待送的附加說明合併成一則使用者訊息，接在該批工具結果之後。
    /// 不插在兩個工具結果之間；送出後清空，避免下一回合殘留。
    pub(super) fn flush_pending_amend(&mut self, messages: &mut Vec<Generation>) {
        let texts = std::mem::take(&mut *self.pending_amend.lock().unwrap());
        if !texts.is_empty() {
            let text = texts.join("\n");
            self.push_user_message(messages, text);
        }
    }

    /// 初始化 `run` / `run_streaming` 的訊息陣列：插入系統提示並注入既有歷史（REQ-010）。
    fn initialize_messages(&mut self, messages: &mut Vec<Generation>) {
        // Insert system prompt as the first message if present
        if let Some(system_prompt) = self.system_text() {
            messages.push(Generation {
        thinking: Vec::new(), usage: None,
                text: system_prompt,
                tool_calls: Vec::new(),
            });
        }
        // REQ-010: inject resumed history between the system prompt and the
        // current user input. The marker (if any) rides along as a system-role
        // generation (see format_messages_for_openai).
        if !self.history.is_empty() {
            messages.extend(std::mem::take(&mut self.history));
        }
    }

    /// FR-168-28：處理 `generate_with_fallback` 的結果，加上 `reject_empty` 與
    /// `emit_assistant_event`。保留的內容一律送出 `assistant` 事件，讓工具呼叫
    /// 與工具結果在 stream-json 中成對出現。
    /// 回傳 `Ok((g, notice))`；`notice` 為 `Some(通知文字)` 表示內容來自斷線保留。
    /// `Err(e)` 表示錯誤應向上拋。
    fn generate_with_preserved(
        &mut self,
        gen_result: Result<Generation, anyhow::Error>,
    ) -> Result<(Generation, Option<&'static str>), anyhow::Error> {
        let (raw_generation, notice) = self.handle_preserved_or_error(gen_result)?;
        let generation = empty_response::reject_empty(raw_generation)?;
        self.emit_assistant_event(&generation);
        Ok((generation, notice))
    }

    /// FR-168-28：處理 `generate_with_fallback` 的結果。
    /// 回傳 `Ok((g, notice))`；`notice` 為 `Some(通知文字)` 表示內容來自斷線保留，
    /// 呼叫端可據此顯示通知；`None` 表示正常生成。
    /// `Err(e)` 表示錯誤應向上拋。
    fn handle_preserved_or_error(
        &mut self,
        gen_result: Result<Generation, anyhow::Error>,
    ) -> Result<(Generation, Option<&'static str>), anyhow::Error> {
        match gen_result {
            Ok(g) => Ok((g, None)),
            Err(err) => {
                if let Some(preserved) = oh_my_moda_model::error::preserved_output_of(&err) {
                    let notice = oh_my_moda_model::error::interruption_notice(&err);
                    Ok((preserved, notice))
                } else {
                    Err(err)
                }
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

    /// 建立 spinner、呼叫 `generate_with_fallback`，停止 spinner，回傳結果。
    async fn generate_with_spinner(
        &mut self,
        start_spinner: bool,
        formatted_prompt: &str,
        tool_definitions: &[serde_json::Value],
        turn_fallback: &mut TurnFallback,
    ) -> Result<Generation, anyhow::Error> {
        let model_spinner = if start_spinner {
            crate::tool_render::Spinner::start(start_spinner, crate::tool_render::THINKING_LABEL)
        } else {
            None
        };
        let gen_result = self
            .generate_with_fallback(formatted_prompt, tool_definitions, turn_fallback)
            .await;
        if let Some(spinner) = model_spinner {
            spinner.stop().await;
        }
        gen_result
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
