use oh_my_moda_model::traits::{Model, Generation, ToolCall};
use serde_json::json;
use crate::terminal_text::strip_terminal_controls;
use crate::tool::Tool;
use crate::plan_mode::PlanModeState;
mod accepted_program_gate;
mod auto_gate;
mod background_notice;
mod block_gate;
mod d009_manual_reason;
mod debug_tools;
mod denial;
mod empty_response;
mod event_gate;
mod events;
mod fallback_exhausted;
pub(crate) use fallback_exhausted::FallbackExhausted;
mod fallback_window;
mod file_gate;
mod auto_compact;
pub(crate) use auto_compact::enabled;
mod overflow_retry;
mod compact_request;
mod claude_md_reload;
mod compact_carry;
mod generate;
mod hook_context;
mod interrupted;
mod local_approval;
mod loop_guard;
mod max_turns;
mod mcp_alias;
mod mcp_refresh;
mod mention_files;
mod merge_args;
mod preserved;
mod permission_request;
mod plan_gate;
mod post_tool_hook;
mod pre_compact_hook;
mod pre_tool_hook;
mod prompt_answer;
mod prompt_hook;
mod protected_paths;
mod offers;
mod rule_decision;
mod rule_files;
pub use max_turns::{configure_print_mode, DEFAULT_MAX_ITERATIONS_INTERACTIVE, LIMIT_PRECEDENCE};
mod safety_gate;
mod session_end;
mod session_start;
mod skill_call;
mod skill_shell;
mod stop_hook;
mod streaming;
mod terminal_prompt;
mod tool_call;
mod tool_error;
mod tool_permission;
mod tool_progress;
mod unsandboxed_gate;
mod updated_input;
mod user_messages;
pub(crate) use user_messages::MID_TURN_NOTE;
pub use user_messages::{InboxFuture, MidTurnInbox};
pub use prompt_hook::{PromptHooks, PromptInputs, UserMessage};
pub use session_end::SessionEndHooks;
pub use session_start::SessionStartHooks;
pub(crate) use session_start::keep_latest;
use oh_my_moda_config::settings::Settings;
use crate::history::HistoryEntry;
#[cfg(test)] use oh_my_moda_config::settings::{PermissionMode, PermissionPrompts}; // 供測試模組的 `use super::*`
use oh_my_moda_config::env;
use std::collections::HashMap;
use std::sync::Arc;
use std::path::PathBuf;
#[cfg(test)] use serde_json::Value; // 同上
use oh_my_moda_config::file_update::pinned::PinnedTable;
use oh_my_moda_config::settings::HookMatcher;
use oh_my_moda_hooks::{FinishedToolCall, HookPaths, Hooks, PostToolBatchInput, PromptContext, StopFailureInput};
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
    /// 子代理的類型，送給 hook 的 `agent_type`（SA-346）。
    pub agent_type: Option<String>,
    /// 子代理的回合：不提供「不再詢問」的第 2 項（SA-355 c-2a）。
    pub is_subagent: bool,
    /// Hooks manager
    hooks: Hooks,
    /// 這一批工具的 PostToolUse hook 要求結束回合（SA-346）。
    hook_stop: Option<post_tool_hook::HookStop>,
    /// Optional system prompt to be sent as the first message with role="system"
    system_prompt: Option<String>,
    /// FR-030-07：`--system-prompt[-file]` 取代時，CLAUDE.md 與動態段落改放第一則使用者訊息。
    /// 每次請求在 `format_messages_for_openai` 中插入；不寫入會話紀錄。
    pub(crate) context_reminder: Option<String>,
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
    /// `UserPromptSubmit` hook 送達的內容，待本回合送給模型前附上（SA-346）。
    pub(crate) prompt_contexts: Vec<PromptContext>,
    /// 核准時附加的說明，待該批工具結果全部加入後再合併成一則使用者訊息（SA-355 commit 2）。
    pub(crate) pending_amend: std::sync::Mutex<Vec<String>>,
    /// PreToolUse hook 的 `additionalContext`，待該批工具結果全部加入後送出（D-202）。
    hook_contexts: std::sync::Mutex<Vec<String>>,
    /// 該批工具碰到的檔案，用來附上有 `paths` 的規則（REQ-182）。
    touched_files: std::sync::Mutex<Vec<PathBuf>>,
    /// 代理定義的 `maxTurns`：子代理上限取 min(既有上限, maxTurns)（SA-381 裁決 7）。
    pub max_turns: Option<u32>,
    /// 設定後，每次工具呼叫都要由它核准，閘門只能拒絕（REQ-047 FR-047-11）。子代理不沿用，因此不要同時提供 Agent 工具。
    pub local_approver: Option<Arc<dyn crate::local_approval::LocalApprover>>,
    /// SA-440：判定時記下的寫入目標 pin `{literal, resolved, (dev, ino)}`；同 literal 路徑以第一次為準。
    pub(crate) pinned: PinnedTable,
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
            agent_type: None,
            is_subagent: false,
            pending_tool_call_ids: Vec::new(),
            hooks,
            hook_stop: None,
            system_prompt,
            context_reminder: None,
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
            prompt_contexts: Vec::new(),
            pending_amend: std::sync::Mutex::new(Vec::new()),
            hook_contexts: std::sync::Mutex::new(Vec::new()),
            touched_files: Default::default(),
            max_turns: None,
            local_approver: None,
            pinned: PinnedTable::new(),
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

    /// 設定目前代理定義的 hook 群組（SA-392）；與設定檔／外掛 hook 共用 `Hooks` 的執行端。
    pub fn set_agent_hooks(&mut self, groups: Vec<(String, HookMatcher)>) {
        self.hooks.set_agent(groups);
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
    ///
    /// 子代理沒有使用者的對話：它收到的委派內容是模型寫的，放進來會影響
    /// auto 模式的分類器安全判定，因此子代理一律回空（REQ-310 FR-310-30）。
    pub(crate) fn recent_user_context(&self) -> Vec<String> {
        if self.is_subagent {
            return Vec::new();
        }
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
        let mut stop = stop_hook::StopState::default();
        // FR-168-28：文字-only 斷線後自動續寫次數（-p、subagent，每回合最多 3 次）。
        let mut text_continues: u32 = 0;
        // REQ-174：turn 範圍的 fallback 狀態；每次 run/run_streaming 重建（FR-174-08）。
        let mut turn_fallback = TurnFallback::default();
        loop {
            // REQ-196：達上限 → wrap-up（計入上限）後以 error_max_turns 結束。
            turn += 1;
            self.discard_pending();
            if guard.limit_reached(turn) {
                return Err(self.stop_at_turn_limit(&mut messages, &mut turn_fallback, &guard, turn).await);
            }
            self.push_background_notices(&mut messages);
            self.push_subscription_notices(&mut messages);
            let spinner = self.render_tool_events && !self.suppress_spinner;
            let (generation, notice) = match self
                .request_generation(&mut messages, spinner, &mut turn_fallback)
                .await
            {
                Ok(g) => g,
                Err(err) => {
                    // StopFailure：API 錯誤結束時觸發（FR-309-23）；不觸發 Stop。
                    if self.hooks.has_stop_failure() {
                        let session = self.hook_session();
                        let sin = session.input();
                        let input = StopFailureInput {
                            session_id: sin.session_id,
                            cwd: sin.cwd,
                            paths: HookPaths {
                                scratchpad_dir: sin.scratchpad_dir,
                                transcript_path: sin.transcript_path,
                                agent: sin.agent,
                            },
                            error: categorize_api_error(&err),
                            last_assistant_message: last_assistant_text(&messages),
                            effort: None,
                            model: None,
                            context_window: None,
                        };
                        let _outcome = self.hooks.run_stop_failure(input).await;
                    }
                    return Err(err);
                }
            };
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
                stop.tool_called();
                // FR-168-28：斷線保留的已完成工具會在此執行（恰好 1 次，未完成的不執行）。
                // 通知已於上方 show_preserved_notice 統一顯示，不寫進對話歷史、不影響 -p stdout。
                // Add the assistant's message with tool calls
                self.record_assistant_tool_calls(&mut messages, &generation);
                self.pending_tool_call_ids = generation.tool_calls.iter().map(|tc| tc.id.clone()).collect();

                let mut tool_results = Vec::new();
                let mut finished_calls: Vec<FinishedToolCall> = Vec::new();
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
                    finished_calls.push(FinishedToolCall {
                        tool_name: tool_call.name.clone(),
                        tool_input: tool_call.args.clone(),
                        tool_use_id: tool_call.id.clone(),
                        tool_response: json!(result_string),
                    });
                    self.push_tool_result(&mut messages, &tool_call_id.clone(), result_string, is_error);
                }
                if let Some(answer) = self.finish_tool_batch(&mut messages, &generation.text, &stop).await? {
                    return Ok(answer);
                }
                // PostToolBatch：一批工具結果全部有結果後、下一個模型請求前觸發一次（FR-309-24）。
                if self.hooks.has_post_tool_batch() {
                    let session = self.hook_session();
                    let sin = session.input();
                    let input = PostToolBatchInput {
                        session_id: sin.session_id,
                        cwd: sin.cwd,
                        scratchpad_dir: sin.scratchpad_dir,
                        transcript_path: sin.transcript_path,
                        permission_mode: sin.permission_mode,
                        agent: sin.agent,
                        tool_calls: finished_calls,
                    };
                    let outcome = self.hooks.run_post_tool_batch(input).await;
                    if let Some(reason) = outcome.stop {
                        let reason = strip_terminal_controls(&reason);
                        self.hold_hook_text(&format!("PostToolBatch hook stopped continuation: {reason}"));
                        return Ok(String::new());
                    }
                    for block in &outcome.blocks {
                        let shown = stop_hook::shorten(&strip_terminal_controls(block));
                        oh_my_moda_config::terminal_output::print(|| eprintln!("ommd: PostToolBatch hook blocking error\n{shown}"));
                    }
                    for context in &outcome.contexts {
                        self.hold_hook_text(&format!("PostToolBatch hook additional context: {}", stop_hook::shorten(context)));
                    }
                    for failure in &outcome.failures {
                        oh_my_moda_config::terminal_output::print(|| eprintln!("warning: PostToolBatch hook failed\n{failure}"));
                    }
                    for message in &outcome.system_messages {
                        self.show_system_messages(&[message.clone()], "PostToolBatch", self.tool_events_visible());
                    }
                }
            } else {
                // No tool calls, we assume the model has returned a final answer.
                if let Some(answer) = self.finish_turn(&generation, &mut messages, &mut stop).await {
                    return Ok(answer);
                }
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
}

/// 將 API 錯誤分類為 StopFailure hook 的 `error` 欄位（FR-309-23）。
fn categorize_api_error(err: &anyhow::Error) -> &'static str {
    let s = err.to_string();
    let lower = s.to_lowercase();
    if lower.contains("auth") || lower.contains("401") || lower.contains("403") {
        "authentication_failed"
    } else if lower.contains("not found") || lower.contains("404") {
        "model_not_found"
    } else if lower.contains("500") || lower.contains("502") || lower.contains("503") || lower.contains("server") {
        "server_error"
    } else {
        "unknown"
    }
}

/// 取回訊息陣列中最近一則非工具結果的 assistant 文字內容。
fn last_assistant_text(messages: &[oh_my_moda_model::traits::Generation]) -> &str {
    for m in messages.iter().rev() {
        if !m.text.starts_with('\x00') && !m.text.is_empty() {
            return &m.text;
        }
    }
    ""
}

#[cfg(test)]
mod tests;
mod mcp_permission;
#[cfg(test)]
mod permission_deny_instead_of_prompting_tests;
