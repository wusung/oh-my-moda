use oh_my_moda_model::traits::{Model, Generation, ToolCall};
use oh_my_moda_model::{error::fallback_status_of, thinking};
use crate::tool::Tool;
use crate::tool::file_access::FileTarget;
use crate::plan_mode::PlanModeState;
mod accepted_program_gate;
mod auto_gate;
mod block_gate;
mod d009_manual_reason;
mod debug_tools;
mod empty_response;
mod file_gate;
mod max_turns;
mod mcp_alias;
mod mcp_refresh;
mod merge_args;
mod pre_tool_hook;
mod prompt_answer;
mod protected_paths;
mod rule_decision;
pub use max_turns::{configure_print_mode, DEFAULT_MAX_ITERATIONS_INTERACTIVE, LIMIT_PRECEDENCE};
use max_turns::LimitSource;
mod safety_gate;
mod skill_call;
mod tool_error;
mod updated_input;
use oh_my_moda_config::settings::{PermissionMode, PermissionPrompts, Settings};
use oh_my_moda_config::env;
use std::collections::HashMap;
use std::sync::Arc;
use std::io::IsTerminal;
use std::path::PathBuf;
use serde_json::{json, Value};
use oh_my_moda_hooks::{Hooks, StopDecision};
use std::pin::Pin;
use std::future::Future;
/// Check if we should show permission notifications (NOT in auto/accept/dontAsk mode).
fn should_show_permission_notification(mode: &PermissionMode, prompts: &PermissionPrompts) -> bool {
    matches!(mode, PermissionMode::Manual) ||
    matches!(mode, PermissionMode::AcceptEdits) ||
    matches!(mode, PermissionMode::Plan) ||
    matches!(mode, PermissionMode::BypassPermissions) ||
    (matches!(prompts, PermissionPrompts::User) && !matches!(mode, PermissionMode::DontAsk))
}
fn is_readonly_tool(tool_name: &str) -> bool {
    match tool_name {
        "read" => true,
        "webfetch" => true,
        "glob" => true,
        "grep" | "Skill" => true,
        _ => oh_my_moda_config::permission::is_plan_mode_tool(tool_name), // FR-203-03：plan 控制工具不受 plan 短路
    }
}
/// 權限閘門結果（SA-153）。
#[derive(Debug)]
enum ToolPermission {
    /// 放行（含 BypassPermissions / Auto / allow 規則命中等）。
    Allow,
    /// 拒絕；字串為完整錯誤訊息（供 tool_result 回饋模型）。
    Deny(String),
    /// 需要互動詢問；字串為原因（附工具描述）。
    NeedsPrompt(String),
    /// 分類器失敗（fail-closed）：互動時強制詢問、非互動時拒絕（FR-180-05）。
    ClassifierFailed(String),
    /// PreToolUse hook 要求詢問，且有人能回答（D-196）。
    HookAsk(pre_tool_hook::HookAsk),
}
/// Build a tool-result `Generation`. When `is_error` is set, the message uses the
/// `\x00TOOL_CALL_ERROR:` sentinel so wire serialization marks it `is_error`.
fn tool_result_message(tool_call_id: &str, content: String, is_error: bool) -> Generation {
    let prefix = if is_error { "\x00TOOL_CALL_ERROR:" } else { "\x00TOOL_CALL_ID:" };
    Generation {
        thinking: Vec::new(), usage: None,
        text: format!("{}{}\n{}", prefix, tool_call_id, content),
        tool_calls: Vec::new(),
    }
}
/// D-005: default number of consecutive identical tool calls that triggers
/// the no-progress abort.
const DEFAULT_NO_PROGRESS_LIMIT: u32 = 3;
fn parse_u32_env(var: &str, default: u32) -> u32 {
    match oh_my_moda_config::env::lookup_env(var) {
        Some(v) => match v.trim().parse::<u32>() {
            Ok(n) if n >= 1 => n,
            _ => {
                eprintln!("warning: {var}='{v}' is not a valid positive integer; using default {default}");
                default
            }
        },
        None => default,
    }
}
/// Consecutive identical tool calls tolerated before the no-progress abort.
/// `OMMD_NO_PROGRESS_LIMIT` (integer ≥ 1; legacy `OMD_NO_PROGRESS_LIMIT` honored with a warning) overrides the default of 3.
fn no_progress_limit() -> u32 {
    parse_u32_env("OMMD_NO_PROGRESS_LIMIT", DEFAULT_NO_PROGRESS_LIMIT)
}
fn truncate_str(s: &str, max: usize) -> String {
    if s.chars().count() <= max {
        return s.to_string();
    }
    let cut: String = s.chars().take(max).collect();
    format!("{cut}…")
}
/// D-005: per-run guard shared by `run` and `run_streaming` — configurable
/// iteration limit, no-progress detection, and a human-readable progress log
/// used for the graceful-stop summary.
struct LoopGuard {
    /// REQ-196：回合上限（`None`＝無上限）與其來源。
    max_iterations: Option<u32>,
    limit_source: LimitSource,
    no_progress_limit: u32,
    progress: Vec<String>,
    last_signature: Option<String>,
    consecutive: u32,
}
impl LoopGuard {
    fn new() -> Self {
        let (max_iterations, limit_source) = max_turns::resolve_turn_limit();
        Self {
            max_iterations,
            limit_source,
            no_progress_limit: no_progress_limit(),
            progress: Vec::new(),
            last_signature: None,
            consecutive: 0,
        }
    }
    /// Register a tool call that is about to be processed. Returns the
    /// consecutive count when the no-progress limit has been reached; the
    /// caller must then abort the loop without executing the repeated call.
    fn register_tool_call(&mut self, name: &str, args: &Value) -> Option<u32> {
        let signature = format!(
            "{}\u{0}{}",
            name,
            serde_json::to_string(args).unwrap_or_default()
        );
        if self.last_signature.as_deref() == Some(signature.as_str()) {
            self.consecutive += 1;
        } else {
            self.last_signature = Some(signature);
            self.consecutive = 1;
        }
        (self.consecutive >= self.no_progress_limit).then_some(self.consecutive)
    }
    /// Record the outcome of a tool call for the progress summary.
    fn record(&mut self, name: &str, args: &Value, outcome: &str) {
        let args_str = truncate_str(&serde_json::to_string(args).unwrap_or_default(), 160);
        let outcome_str = truncate_str(outcome, 200);
        self.progress.push(format!("{name}({args_str}) -> {outcome_str}"));
    }
    fn progress_summary(&self) -> String {
        if self.progress.is_empty() {
            return "  (no tool calls executed)".to_string();
        }
        self.progress
            .iter()
            .enumerate()
            .map(|(i, p)| format!("  {}. {p}", i + 1))
            .collect::<Vec<_>>()
            .join("\n")
    }
}
// ── REQ-174: fallbackModel 備援模型鏈 ─────────────────────────────
/// 格式化 fallback 切換通知（FR-174-09）：單行、無 ANSI、不含機密；
/// 僅在實際發生切換時輸出一次。
fn format_fallback_notice(primary: &str, chosen: &str, status: u16) -> String {
    format!("notice: model-fallback from={primary} to={chosen} reason=http_{status}")
}
/// 單一 turn 內的 fallback 狀態（FR-174-07/08）。每個 `run`/`run_streaming`
/// 呼叫都會重建，因此下一個 turn 一定先以 primary 發出請求。
#[derive(Default)]
struct TurnFallback {
    /// turn 內黏著的鏈索引（FR-174-07：一旦切換，本 turn 後續請求沿用）。
    sticky_chain_index: Option<usize>,
    /// 上一次實際服務請求的模型名（用於避免重複輸出 notice）。
    last_served: Option<String>,
    /// 本 turn 內所有失敗紀錄（name, class），用於鏈耗盡時的錯誤訊息。
    failures: Vec<(String, String)>,
}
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
    /// REQ-197-06：session scratchpad 絕對路徑（啟用時），傳入 hook stdin
    /// JSON 的 `scratchpad_dir` 欄位與權限豁免判斷。
    pub scratchpad_dir: Option<PathBuf>,
    /// REQ-071: parent_tool_use_id tag for forwarded subagent events.
    pub parent_tool_use_id: Option<String>,
    /// 本回合載入、待下一個請求送出的技能（REQ-291）。
    skill_launches: Vec<crate::tool::skill::SkillLaunch>,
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
            event_sink: None,
            include_partial_messages: false,
            event_model: None,
            render_tool_events: false,
            scratchpad_dir: None,
            parent_tool_use_id: None,
            skill_launches: Vec::new(),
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
    /// Emit a raw event to the registered sink, if any (SA-012).
    fn emit(&mut self, event: serde_json::Value) {
        if let Some(sink) = self.event_sink.as_mut() {
            sink(event);
        }
    }
    /// Emit an `assistant` event carrying the given generation (SA-012).
    fn emit_assistant_event(&mut self, generation: &Generation) {
        if self.event_sink.is_none() {
            return;
        }
        let mut content = thinking::to_content(&generation.thinking);
        if !generation.text.is_empty() {
            content.push(json!({"type": "text", "text": generation.text}));
        }
        for tc in &generation.tool_calls {
            content.push(json!({
                "type": "tool_use",
                "id": tc.id,
                "name": tc.name,
                "input": tc.args,
            }));
        }
        let stop_reason = if generation.tool_calls.is_empty() { "end_turn" } else { "tool_use" };
        let mut message = json!({
            "role": "assistant",
            "model": self.event_model.clone().unwrap_or_default(),
            "content": content,
            "stop_reason": stop_reason,
        });
        if let Some(u) = &generation.usage {
            message["usage"] = json!({
                "input_tokens": u.input_tokens,
                "output_tokens": u.output_tokens,
            });
        }
        if let Some(ref pid) = self.parent_tool_use_id {
            message["parent_tool_use_id"] = json!(pid);
        }
        let session_id = self.session_id.clone();
        self.emit(json!({
            "type": "assistant",
            "message": message,
            "session_id": session_id,
        }));
    }
    /// Emit a `user` event carrying a `tool_result` block (SA-012).
    fn emit_tool_result_event(&mut self, tool_call_id: &str, content: &str, is_error: bool) {
        if self.event_sink.is_none() {
            return;
        }
        let session_id = self.session_id.clone();
        self.emit(json!({
            "type": "user",
            "message": {
                "role": "user",
                "content": [{
                    "type": "tool_result",
                    "tool_use_id": tool_call_id,
                    "content": content,
                    "is_error": is_error,
                }]
            },
            "session_id": session_id,
        }));
    }
    /// Record a tool result in history and emit the corresponding `user` event.
    fn push_tool_result(&mut self, messages: &mut Vec<Generation>, tool_call_id: &str, content: String, is_error: bool) {
        messages.push(tool_result_message(tool_call_id, content.clone(), is_error));
        self.record_tool_result(tool_call_id, &content, is_error);
        self.emit_tool_result_event(tool_call_id, &content, is_error);
    }
    /// 收集所有工具的 OpenAI 函式定義（run 與 run_streaming 共用）。
    fn tool_definitions(&self) -> Vec<Value> {
        let mut tool_definitions = Vec::new();
        for (_name, tool) in &self.tools {
            tool_definitions.push(json!({
                "type": "function",
                "function": {
                    "name": tool.name(),
                    "description": tool.description(),
                    "parameters": tool.input_schema()
                }
            }));
        }
        tool_definitions
    }
    fn record_assistant_tool_calls(&mut self, messages: &mut Vec<Generation>, generation: &Generation) {
        self.record_assistant(&mcp_alias::rename_mcp_history_calls(messages, generation));
    }
    /// Append an entry to the session history file (if recording is enabled).
    fn record_history(&self, entry: crate::history::HistoryEntry) {
        if let Some(rec) = &self.history_recorder {
            rec.record(entry);
        }
    }
    /// Record an assistant message (with or without tool calls).
    fn record_assistant(&self, generation: &Generation) {
        if let Some(rec) = &self.history_recorder {
            rec.record_assistant(generation); // D-048：附 stop_reason／usage
        }
    }
    /// Record a tool result message (keeps tool_use/tool_result pairs intact).
    fn record_tool_result(&self, tool_call_id: &str, content: &str, is_error: bool) {
        self.record_history(crate::history::HistoryEntry::ToolResult {
            tool_call_id: tool_call_id.to_string(),
            content: content.to_string(),
            is_error,
        });
    }
    /// 沒有 hook 決策時的 [`Self::gate_target`]。
    #[cfg(test)]
    async fn permission_gate(&self, tool_name: &str, tool_args: &Value) -> ToolPermission {
        self.gate_target(tool_name, tool_args, self.file_target(tool_name, tool_args).as_ref(), &Default::default()).await
    }
    /// 權限閘門（SA-153）：評估規則＋模式矩陣；deny 於所有模式生效；fail_closed 鉗制放行。
    /// `target` 是本次呼叫已正規化的檔案（D-148），放行後工具以同一個路徑執行；`hook` 是 PreToolUse hook 的決策。
    async fn gate_target(&self, tool_name: &str, tool_args: &Value, target: Option<&FileTarget>, hook: &pre_tool_hook::HookGate) -> ToolPermission {
        if tool_name == crate::tool::skill::SKILL_TOOL_NAME { return self.skill_permission(tool_args, hook).await; }
        let settings = &self.settings;
        let mapped = oh_my_moda_hooks::claude_tool_name(tool_name);
        let arg = target.map(|t| t.raw().to_string()).or_else(|| file_gate::bash_command(tool_name, tool_args));
        let gate_args = target.map_or_else(|| tool_args.clone(), |t| t.gate_args(tool_args)); let tool_args = &gate_args;
        let shown = arg.as_deref().map_or_else(|| mapped.clone(), |a| format!("{mapped}({a})"));
        let cwd = std::env::current_dir().unwrap_or_else(|_| std::path::PathBuf::from(".")); let home = std::env::var_os("HOME").map(std::path::PathBuf::from);
        // Bash 前置拒絕：denyRead 軟檢查、sandbox 可用性與網路、系統破壞指令（SA-305：見 safety_gate::bash_pre_deny_checks）。
        if let Some(deny) = safety_gate::bash_pre_deny_checks(tool_name, tool_args, settings, &cwd, home.as_deref()) {
            return deny;
        }
        let (mode, prompts) = oh_my_moda_config::permission_gate::apply_gate(self.plan_mode.get(), settings.permissions.prompts, &settings.disable_bypass_gate, &settings.disable_auto_gate); // REQ-173: gate before decide()
        let rule = accepted_program_gate::apply(
            tool_name,
            tool_args,
            &cwd,
            rule_decision::evaluate(tool_name, tool_args, settings, self.tools.get(tool_name), mode, arg.as_deref(), target),
        );
        let class = self.classify(tool_name, tool_args, &cwd, home.as_deref());
        let interactive = std::io::stdin().is_terminal();
        let answerable = prompt_answer::decide_interactive(settings, interactive);
        // REQ-172：working-directory 圍欄（deny 同層，先於 allow / mode 放行；bypassPermissions 亦不放行，與 deny 規則並列的硬性邊界）。
        if let Some(reason) = self.hard_denial(tool_name, tool_args, target).or_else(|| hook.worktree_denial(tool_name, tool_args, settings)) {
            return ToolPermission::Deny(reason);
        }
        // REQ-197-02：scratchpad 內路徑免權限提示（deny 規則仍優先）；SA-314：本會話存檔的工具輸出可讀。
        let own_file = (crate::scratchpad::exempts_permission(self.scratchpad_dir.as_deref(), &rule, tool_name, tool_args, &cwd)
            && !protected_paths::overrides_scratchpad(mode, &class)) || crate::tool::output_limit::exempts_permission(&rule, tool_name, tool_args, &cwd);
        match oh_my_moda_config::permission::decide_with_hook(
            mode,
            prompts,
            answerable,
            class,
            &rule,
            hook.vote,
            settings.permissions_fail_closed,
            settings.fail_closed_source.as_deref(),
            &shown,
        ) {
            oh_my_moda_config::permission::Decision::Deny { reason } => rule_decision::noted(ToolPermission::Deny(rule_decision::explained_call(reason, settings, &rule, target, file_gate::bash_command(tool_name, tool_args))), &rule, tool_name, arg.as_deref(), settings, mode),
            // 先於 own_file：scratchpad 與存檔的工具輸出也要詢問（FR-004-08）。
            oh_my_moda_config::permission::Decision::HookAsk => hook.ask_permission(settings, prompts, answerable),
            _ if own_file => ToolPermission::Allow,
            oh_my_moda_config::permission::Decision::HookAllow => ToolPermission::Allow,
            oh_my_moda_config::permission::Decision::Allow => {
                // Auto mode：放行前經權限分類器（REQ-180）；明示 --permission-prompts auto 不走分類器（D-070）。
                if matches!(mode, PermissionMode::Auto) {
                    return self.classifier_permission(prompts, interactive, tool_name, tool_args).await;
                }
                ToolPermission::Allow
            }
            oh_my_moda_config::permission::Decision::Prompt { reason } =>
                rule_decision::noted(d009_manual_reason::on_prompt_permission(mode, prompts, settings.permissions.deny_instead_of_prompting, &mapped, &reason), &rule, tool_name, arg.as_deref(), settings, mode),
        }
    }
    /// 拒絕一次呼叫：記入進度摘要、顯示、回傳 (tool_result, is_error)。
    fn refuse(&self, call: &ToolCall, outcome: &str, msg: String, guard: &mut LoopGuard, tool_results: &mut Vec<String>, show: bool) -> (String, bool) {
        guard.record(&call.name, &call.args, outcome);
        if self.render_tool_events {
            crate::tool_render::render_refusal(&msg, show);
        }
        tool_results.push(msg.clone());
        (msg, true)
    }
    /// Process a single tool call, handling permissions, hooks, and execution.
    /// Updates guard and tool_results as side effects.
    /// `prepared` 是呼叫端已執行 hook 的結果；`None` 時在這裡執行。同一次呼叫不得執行兩次 hook（D-196）。
    /// Returns (result, is_error)：權限／hook 拒絕、找不到工具、執行失敗一律 is_error=true（D-035）；
    /// Bash 非 0 結束碼由 tool_error 判定（D-038）。呼叫端直接採用，不再以字串猜測。
    /// Returns Err if the tool call should abort the loop due to no-progress detection.
    async fn process_tool_call(
        &mut self,
        tool_call: &ToolCall,
        prepared: Option<pre_tool_hook::Prepared>,
        arguments: Option<&Value>,
        guard: &mut LoopGuard,
        tool_results: &mut Vec<String>,
        render_tool_events: bool,
    ) -> Result<(String, bool), anyhow::Error> {
        // D-005: no-progress detection — abort before executing a
        // tool call identical (name + args) to the previous N-1 calls.
        if let Some(count) = guard.register_tool_call(&tool_call.name, &tool_call.args) {
            return Err(guard.no_progress_abort(&tool_call.name, count));
        }
        let prepared = match prepared {
            Some(prepared) => prepared,
            None => self.prepare_call(tool_call).await,
        };
        let call = &prepared.call;
        // FR-200-01: one header line per tool call, before any
        // permission prompt or execution. 顯示生效參數。
        if render_tool_events {
            crate::tool_render::render_tool_call(&call.name, &call.args);
        }
        prepared.show_notices(render_tool_events);
        if let Some(msg) = &prepared.denied {
            return Ok(self.refuse(tool_call, &format!("denied by hook: {msg}"), msg.clone(), guard, tool_results, render_tool_events));
        }
        let show_denial = render_tool_events && self.settings.permissions.prompts != PermissionPrompts::Auto;
        // hook 可能改變檔案系統，所以在 hook 之後才解析。
        let target = self.file_target(&call.name, &call.args);
        // SA-153：settings deny 優先序已併入 gate_target（deny > ask > allow）。
        let answer = match self.registered_target_gate(&call.name, &call.args, target.as_ref(), &prepared.hook).await {
            ToolPermission::Deny(msg) => {
                return Ok(self.refuse(tool_call, &format!("denied: {msg}"), msg, guard, tool_results, show_denial));
            }
            ToolPermission::NeedsPrompt(reason) => self.answer_prompt(call, arguments, &reason).await?,
            ToolPermission::HookAsk(ask) => self.answer_hook_ask(call, arguments, &ask).await?,
            ToolPermission::Allow => prompt_answer::PromptAnswer::Allow(None),
            ToolPermission::ClassifierFailed(msg) => {
                if let Some(denied_msg) =
                    self.classifier_failed_denied(call, arguments, &msg, guard, tool_results, render_tool_events).await?
                {
                    return Ok((denied_msg, true));
                }
                prompt_answer::PromptAnswer::Allow(None)
            }
        };
        // REQ-043：`updated` 是 prompt tool 的 updatedInput；不重跑 hook。
        let updated = match answer {
            prompt_answer::PromptAnswer::Allow(updated) => updated,
            prompt_answer::PromptAnswer::Deny(msg) => {
                return Ok(self.refuse(tool_call, &msg.clone(), msg, guard, tool_results, show_denial));
            }
        };
        let merged_args = merge_args::merge_global_args(updated.as_ref().unwrap_or(&call.args), arguments);

        // 核准後、執行前的檢查：檔案工具重驗 deny（D-148）、worktree 隔離（REQ-189）。
        let target = match self.check_before_run(&call.name, &call.args, &merged_args, target) {
            Ok(target) => target,
            Err(msg) => return Ok(self.refuse(tool_call, &format!("denied: {msg}"), msg, guard, tool_results, render_tool_events)),
        };
        if let Some(tool) = self.tools.get(&tool_call.name) {
            self.tag_agent_tool_call(tool, &tool_call.name, &tool_call.id);
            // 執行前讀取原內容，供成功後顯示差異（REQ-315 FR-315-09）
            let file = crate::tool_render::FilePreview::read(render_tool_events, &tool_call.name, &merged_args, target.as_ref());
            let tool_spinner = crate::tool_render::Spinner::start(
                render_tool_events,
                &crate::tool_render::display_name(&tool_call.name),
            );
            let (result, is_error) = match self.run_tool(tool, &tool_call.name, merged_args, target.as_ref()).await {
                Ok(res) => { let failed = tool_error::invoke_result_failed(&res); (res, failed) }
                Err(e) => (json!({"error": format!("{:#}", e)}), true),
            };
            if let Some(spinner) = tool_spinner {
                spinner.stop().await;
            }
            // Add tool result as a tool message
            let result_string = self.tool_result_text(&tool_call.name, result);
            if render_tool_events {
                crate::tool_render::render_tool_result(&result_string, is_error, file);
            }
            guard.record(&tool_call.name, &tool_call.args, &if is_error { format!("error: {result_string}") } else { result_string.clone() });
            tool_results.push(format!("Tool {} executed", tool_call.name));
            Ok((result_string, is_error))
        } else {
            // Add error as a tool message
            let error_msg = tool_error::missing_tool_message(&tool_call.name);
            guard.record(&tool_call.name, &tool_call.args, "tool not found");
            if render_tool_events {
                crate::tool_render::render_refusal(&error_msg, true);
            }
            tool_results.push(error_msg.clone());
            Ok((error_msg, true))
        }
    }

    /// REQ-180 FR-180-05(c)：分類器失敗不可自動核准，不得放寬為放行。
    /// 互動時強制詢問使用者；使用者拒絕、非 TTY 或 stdin 關閉時回傳拒絕訊息（Some），供呼叫端
    /// 作為 tool_result 回傳給模型；使用者核准時回傳 None，呼叫端繼續執行該工具。
    async fn classifier_failed_denied(
        &self,
        tool_call: &ToolCall,
        arguments: Option<&Value>,
        msg: &str,
        guard: &mut LoopGuard,
        tool_results: &mut Vec<String>,
        render_tool_events: bool,
    ) -> Result<Option<String>, anyhow::Error> {
        let ToolCall { name: tool_name, args: tool_args, .. } = tool_call;
        let description = format!("{}: {msg}", crate::classifier::tool_description(tool_name, tool_args));
        if self.ask_after_classifier_failure(tool_call, arguments, msg, &description).await? {
            return Ok(None);
        }
        let denied_msg = format!("Permission denied (deny) for tool {tool_name}: {}", auto_gate::classifier_unavailable_msg(&description));
        guard.record(tool_name, tool_args, &denied_msg);
        if render_tool_events {
            crate::tool_render::render_refusal(&denied_msg, true);
        }
        tool_results.push(denied_msg.clone());
        Ok(Some(denied_msg))
    }

    /// Convert internal message format to OpenAI message format
    fn format_messages_for_openai(&self, messages: &[Generation]) -> String {
        let mut openai_messages = Vec::new();

        for (i, msg) in messages.iter().enumerate() {
            if !msg.tool_calls.is_empty() {
                // Assistant message with tool calls
                let mut assistant_message = serde_json::Map::new();
                assistant_message.insert("role".to_string(), json!("assistant"));
                assistant_message.insert("content".to_string(), json!(msg.text));
                thinking::attach(&mut assistant_message, &msg.thinking);
                let mut tool_calls = Vec::new();
                for tool_call in &msg.tool_calls {
                    let mut tc = serde_json::Map::new();
                    tc.insert("id".to_string(), json!(&tool_call.id));
                    tc.insert("type".to_string(), json!("function"));
                    let mut function = serde_json::Map::new();
                    function.insert("name".to_string(), json!(&tool_call.name));
                    // OpenAI wire format: `arguments` is a JSON string. If the
                    // args are already a string, use it verbatim (no double-encode).
                    let arguments = match &tool_call.args {
                        Value::String(s) => Value::String(s.clone()),
                        other => Value::String(
                            serde_json::to_string(other).unwrap_or_else(|_| "null".to_string()),
                        ),
                    };
                    function.insert("arguments".to_string(), arguments);
                    tc.insert("function".to_string(), json!(function));
                    tool_calls.push(json!(tc));
                }
                assistant_message.insert("tool_calls".to_string(), json!(tool_calls));
                openai_messages.push(json!(assistant_message));
            } else {
                // Check if this is a tool result message with prefix
                let (mut role, mut content) = crate::history::assistant_text::plain_role(
                    &msg.text,
                    i == 0 && self.system_prompt.is_some(),
                );
                let mut tool_call_id = None;
                let mut is_error = false;
                let sentinel = if let Some(stripped) = msg.text.strip_prefix("\x00TOOL_CALL_ERROR:") {
                    is_error = true;
                    Some(stripped)
                } else {
                    msg.text.strip_prefix("\x00TOOL_CALL_ID:")
                };
                if let Some(stripped) = sentinel {
                    if let Some(pos) = stripped.find('\n') {
                        let id = &stripped[..pos];
                        content = stripped[pos+1..].to_string();
                        role = "tool";
                        tool_call_id = Some(id.to_string());
                    }
                }

                let mut message = serde_json::Map::new();
                message.insert("role".to_string(), json!(role));
                message.insert("content".to_string(), json!(content));
                thinking::attach(&mut message, &msg.thinking);
                if let Some(id) = tool_call_id {
                    message.insert("tool_call_id".to_string(), json!(id));
                    if is_error {
                        message.insert("is_error".to_string(), json!(true));
                    }
                }

                openai_messages.push(json!(message));
            }
        }

        serde_json::to_string(&openai_messages).unwrap_or_else(|_| "[]".to_string())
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
        crate::autocompact::apply_autocompact(&self.settings, &mut self.history);
        // REQ-010: inject resumed history between the system prompt and the
        // current user input. The marker (if any) rides along as a system-role
        // generation (see format_messages_for_openai).
        if !self.history.is_empty() {
            messages.extend(std::mem::take(&mut self.history));
        }

        // Add user prompt
        messages.push(Generation {
        thinking: Vec::new(), usage: None,
            text: prompt.clone(),
            tool_calls: Vec::new(),
        });
        self.record_history(crate::history::HistoryEntry::User { text: prompt });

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
            // Format messages for the model API
            let formatted_prompt = self.next_request(&mut messages);
            let tool_definitions = debug_tools::announce(self.refreshed_tool_definitions().await);

            // Generate a response from the model with tool definitions.
            // An event sink registered via SA-012 streams raw model SSE events
            // (wrapped as `stream_event` when enabled); REQ-174 wraps the call
            // in the fallback-model chain (5xx-only switching).
            let model_spinner =
                crate::tool_render::Spinner::start(self.render_tool_events, crate::tool_render::THINKING_LABEL);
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
            if self.render_tool_events
                && !generation.text.is_empty()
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
            } else {
                // No tool calls, we assume the model has returned a final answer.
                let _hook_cwd = std::env::current_dir()
                    .map(|p| p.to_string_lossy().into_owned())
                    .unwrap_or_default();
                match self.hooks.run_stop(&self.session_id, &_hook_cwd, self.scratchpad_dir.as_deref()).await {
                    StopDecision::Block(reason) => {
                        if stop_blocks >= 2 {
                            eprintln!(
                                "warning: Stop hook blocked the stop {} times (limit 2); forcing stop",
                                stop_blocks + 1
                            );
                            self.record_assistant(&generation);
                            return Ok(generation.text);
                        }
                        stop_blocks += 1;
                        messages.push(Generation {
        thinking: Vec::new(), usage: None,
                            text: reason,
                            tool_calls: Vec::new(),
                        });
                        continue;
                    }
                    StopDecision::Allow => {
                        self.record_assistant(&generation);
                        return Ok(generation.text);
                    }
                }
            }
        }
    }

    /// Run the agentic loop with streaming output via callback.
    /// This function will continue to call the model and execute tools until the model returns a final answer.
    /// The `callback` function is called with each chunk of output as it's generated.
    /// The `arguments` parameter provides default arguments that are merged into every tool call.
    pub async fn run_streaming<F>(&mut self, prompt: String, arguments: Option<serde_json::Value>, mut callback: F) -> Result<String, anyhow::Error>
    where
        F: FnMut(String) -> Pin<Box<dyn Future<Output = ()> + Send>> + Send,
    {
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
        crate::autocompact::apply_autocompact(&self.settings, &mut self.history);
        // REQ-010: inject resumed history between the system prompt and the
        // current user input. The marker (if any) rides along as a system-role
        // generation (see format_messages_for_openai).
        if !self.history.is_empty() {
            messages.extend(std::mem::take(&mut self.history));
        }

        // Add user prompt
        messages.push(Generation {
        thinking: Vec::new(), usage: None,
            text: prompt.clone(),
            tool_calls: Vec::new(),
        });
        self.record_history(crate::history::HistoryEntry::User { text: prompt.clone() });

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
            // Format messages for the model API
            let formatted_prompt = self.next_request(&mut messages);
            let _hook_cwd = std::env::current_dir()
                .map(|p| p.to_string_lossy().into_owned())
                .unwrap_or_default();

            let tool_definitions = debug_tools::announce(self.refreshed_tool_definitions().await);

            // Generate a response from the model with tool definitions (REQ-174 fallback chain).
            let model_spinner =
                crate::tool_render::Spinner::start(self.render_tool_events, crate::tool_render::THINKING_LABEL);
            let gen_result = self
                .generate_with_fallback(&formatted_prompt, &tool_definitions, &mut turn_fallback)
                .await;
            if let Some(spinner) = model_spinner {
                spinner.stop().await;
            }
            let generation = empty_response::reject_empty(gen_result?)?;

            // Send the model's text response to the callback
            if !generation.text.is_empty() {
                callback(generation.text.clone()).await;
            }
            if self.render_tool_events
                && !generation.text.is_empty()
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
                    // D-005: no-progress detection — abort before executing a
                    // tool call identical (name + args) to the previous N-1 calls.
                    if let Some(count) = guard.register_tool_call(&tool_call.name, &tool_call.args) {
                        let err = guard.no_progress_abort(&tool_call.name, count);
                        return Err(self.stop_after_tool_error(err, &tool_call_id, &mut messages, &mut turn_fallback, &guard, turn).await);
                    }
                    // hook 只在這裡執行一次；process_tool_call() 沿用同一份結果與生效參數（D-196）。
                    let prepared = self.prepare_call(&tool_call).await;
                    let permission = self.prepared_gate(&prepared).await;
                    let hook_asks = matches!(permission, ToolPermission::HookAsk(_));
                    match permission {
                        ToolPermission::Deny(msg) => {
                            prepared.show_notices(self.render_tool_events);
                            guard.record(&tool_call.name, &tool_call.args, &format!("denied: {msg}"));
                            messages.push(tool_result_message(&tool_call_id, msg.clone(), true));
                            self.record_tool_result(&tool_call_id, &msg, true);
                            tool_results.push(msg.clone());
                            callback(format!("\x00TOOL_CALL_ERROR:{}\n{}", tool_call_id, msg)).await;
                            continue;
                        }
                        ToolPermission::NeedsPrompt(reason) => {
                            // Check if we should show permission notifications based on mode and prompts
                            if should_show_permission_notification(&self.plan_mode.get(), &self.settings.permissions.prompts) {
                                // 詢問交給 process_tool_call()（先顯示工具標頭再詢問，FR-200-01）；這裡再問一次會讓使用者被問兩次、
                                // 只回一次 y 就卡住（ac200_07；DEVELOP-REGRESS-37237a7）。
                            } else {
                                // Minimize permission notifications: automatically deny in auto/accept/dontAsk mode
                                let denied_msg = prompt_answer::auto_denied_message(self.settings.permissions.prompts, &tool_call.name, &prepared.call.args, &reason);
                                guard.record(&tool_call.name, &tool_call.args, &denied_msg);
                                messages.push(tool_result_message(&tool_call_id, denied_msg.clone(), true));
                                self.record_tool_result(&tool_call_id, &denied_msg, true);
                                tool_results.push(denied_msg.clone());
                                callback(format!("\x00TOOL_CALL_ERROR:{}\n{}", tool_call_id, denied_msg)).await;
                                continue; // Skip the rest of the loop for this tool call
                            }
                        }
                        // 詢問交給 process_tool_call()；每個模式都要問，包含 dontAsk。
                        ToolPermission::Allow | ToolPermission::HookAsk(_) => {}
                        ToolPermission::ClassifierFailed(msg) => {
                            if let Some(denied_msg) = self.classifier_failed_denied(
                                &prepared.call, arguments.as_ref(), &msg, &mut guard, &mut tool_results, self.render_tool_events,
                            ).await? {
                                messages.push(tool_result_message(&tool_call_id, denied_msg.clone(), true));
                                self.record_tool_result(&tool_call_id, &denied_msg, true);
                                tool_results.push(denied_msg.clone());
                                callback(format!("\x00TOOL_CALL_ERROR:{}\n{}", tool_call_id, denied_msg)).await;
                                continue;
                            }
                        }
                    }

                    if self.plan_mode.get() == PermissionMode::Plan && self.tools.contains_key(&tool_call.name) && !hook_asks {
                        if is_readonly_tool(&tool_call.name) {
                        } else {
                            let plan_msg = format!("tool \"{}\" not executed: plan mode — present the plan via ExitPlanMode for approval", tool_call.name);
                            guard.record(&tool_call.name, &tool_call.args, "planned (not executed, plan mode)");
                            messages.push(tool_result_message(&tool_call_id, plan_msg.clone(), false));
                            self.record_tool_result(&tool_call_id, &plan_msg, false);
                            tool_results.push(plan_msg.clone());
                            callback(format!("\x00TOOL_CALL_ID:{}\n{}", tool_call_id, plan_msg)).await;
                            continue;
                        }
                    }

                    let (result_string, is_error) = match self.process_tool_call(
                        &tool_call,
                        Some(prepared),
                        arguments.as_ref(),
                        &mut guard,
                        &mut tool_results,
                        self.render_tool_events,
                    ).await {
                        Ok(result) => result,
                        Err(e) => return Err(self.stop_after_tool_error(e, &tool_call_id, &mut messages, &mut turn_fallback, &guard, turn).await),
                    };
                    let prefix = if is_error { "\x00TOOL_CALL_ERROR:" } else { "\x00TOOL_CALL_ID:" };
                    messages.push(tool_result_message(&tool_call_id.clone(), result_string.clone(), is_error));
                    self.record_tool_result(&tool_call_id.clone(), &result_string, is_error);
                    callback(format!("{}{}\n{}", prefix, tool_call_id.clone(), result_string)).await;
                }
            } else {
                // No tool calls, we assume the model has returned a final answer.
                let mut full_output = String::with_capacity(prompt.len() + generation.text.len() + 1);
                full_output.push_str(&prompt);
                full_output.push('\n');
                full_output.push_str(&generation.text);
                match self.hooks.run_stop(&self.session_id, &_hook_cwd, self.scratchpad_dir.as_deref()).await {
                    StopDecision::Block(reason) => {
                        if stop_blocks >= 2 {
                            eprintln!(
                                "warning: Stop hook blocked the stop {} times (limit 2); forcing stop",
                                stop_blocks + 1
                            );
                            self.record_assistant(&generation);
                            return Ok(full_output);
                        }
                        stop_blocks += 1;
                        messages.push(Generation {
                            thinking: Vec::new(), usage: None,
                            text: reason,
                            tool_calls: Vec::new(),
                        });
                        continue;
                    }
                    StopDecision::Allow => {
                        self.record_assistant(&generation);
                        return Ok(full_output);
                    }
                }
            }
        }
    }
    /// primary 模型名：優先取模型實例回報的名稱，退到 settings 解析結果。
    fn primary_model_name(&self) -> String {
        self.model
            .model_name()
            .unwrap_or_else(|| self.settings.model_name())
    }

    /// 呼叫單一模型一次；SA-012 事件 sink 註冊時走 `generate_with_events`，否則 `generate`。
    async fn generate_once(
        &mut self,
        model: &Arc<dyn Model>,
        formatted_prompt: &str,
        tool_definitions: &[Value],
    ) -> Result<Generation, anyhow::Error> {
        if self.event_sink.is_some() {
            let include_partial = self.include_partial_messages;
            let sink = self.event_sink.as_mut().expect("checked is_some");
            model
                .generate_with_events(formatted_prompt, Some(tool_definitions.to_vec()), &mut |raw| {
                    if include_partial {
                        sink(json!({"type": "stream_event", "event": raw}));
                    }
                })
                .await
        } else {
            crate::stream_status::generate(model, formatted_prompt, tool_definitions.to_vec(), self.render_tool_events).await
        }
    }

    /// REQ-174：以 fallback 鏈呼叫模型。
    ///
    /// 依 `turn.sticky_chain_index`（若有）從鏈中該位置開始；否則先 primary、
    /// 再依鏈序嘗試。僅 HTTP 5xx 觸發切換；其餘錯誤原樣返回。鏈耗盡時回傳
    /// 列出 primary 與所有已試模型及其狀態的錯誤（不含 body）。
    async fn generate_with_fallback(
        &mut self,
        formatted_prompt: &str,
        tool_definitions: &[Value],
        turn: &mut TurnFallback,
    ) -> Result<Generation, anyhow::Error> {
        let primary = self.primary_model_name();
        // FR-174-13／FR-175-10：使用點再依模型政策過濾（防禦非 load_settings 路徑建構的 Settings）。
        // removed > 0 → 一行 stderr 警告；過濾後為空視同未設（鏈為空 → 無候選，原 5xx 行為不變）。
        let chain = {
            let raw = self.settings.fallback_model.clone().unwrap_or_default();
            let (kept, removed) = oh_my_moda_config::model_policy::filter_fallback_chain(
                &raw,
                &self.settings.model_policy,
            );
            if removed > 0 {
                eprintln!("warning: fallbackModel：{removed} 個條目被模型政策移除");
            }
            kept
        };

        // 候選集：(名稱, 模型實例, 鏈索引)。sticky 時略過 primary 與先前已排除的條目。
        let mut candidates: Vec<(String, Option<Arc<dyn Model>>, Option<usize>)> = Vec::new();
        match turn.sticky_chain_index {
            Some(start) => {
                for (i, entry) in chain.iter().enumerate().skip(start) {
                    candidates.push((entry.clone(), self.model.with_model(entry), Some(i)));
                }
            }
            None => {
                candidates.push((primary.clone(), Some(self.model.clone()), None));
                for (i, entry) in chain.iter().enumerate() {
                    candidates.push((entry.clone(), self.model.with_model(entry), Some(i)));
                }
            }
        }

        let mut last_status: Option<u16> = None;
        // FR-168-24：後面還有可用候選時，同一模型的 5xx 只重試 2 次就切換。
        let last_usable = candidates.iter().rposition(|(_, model, _)| model.is_some());
        for (i, (name, model, chain_index)) in candidates.into_iter().enumerate() {
            let Some(model) = model else {
                turn.failures.push((name.clone(), "model switch unsupported".to_string()));
                continue;
            };
            match self.generate_once(&retry_scope(model, Some(i) < last_usable), formatted_prompt, tool_definitions).await {
                Ok(generation) => {
                    if chain_index.is_some() {
                        if turn.last_served.as_deref() != Some(name.as_str()) {
                            let status = last_status.unwrap_or(0);
                            eprintln!("{}", format_fallback_notice(&primary, &name, status));
                        }
                        turn.sticky_chain_index = chain_index;
                    }
                    turn.last_served = Some(name);
                    return Ok(generation);
                }
                Err(err) => {
                    // REQ-245：保險絲標記失敗時，原始錯誤寫入 turn.failures；鏈非空則 continue，空則 return Err(原始錯誤)。
                    if chain_index.is_none() {
                        if let Some(to) = oh_my_moda_model::safeguard::detect_switch(&err, &name) {
                            if let Some(alt_model) = self.model.with_model(&to) {
                                eprintln!("notice: model-safeguard-switch from={name} to={to}");
                                match self.generate_once(&retry_scope(alt_model, Some(i) < last_usable), formatted_prompt, tool_definitions).await {
                                    Ok(generation) => return Ok(generation),
                                    Err(err2) => {
                                        turn.failures.push((name.clone(), format!("safeguard alternative {to} failed: {err2}; original: {err}")));
                                        if chain.is_empty() { return Err(err); }
                                        continue;
                                    }
                                }
                            }
                        }
                    }
                    match fallback_status_of(&err) {
                        Some(status) if (500..=599).contains(&status) => {
                            turn.failures.push((name.clone(), format!("HTTP {status}")));
                            last_status = Some(status);
                            if chain.is_empty() {
                                // 未設定鏈：原樣返回錯誤（零行為變更路徑）。
                                return Err(err);
                            }
                            // 否則試下一個候選。
                        }
                        // 非 5xx（含 4xx／transport／parse）：原樣返回。
                        _ => return Err(err),
                    }
                }
            }
        }

        // 鏈耗盡（或所有候選皆無法具現化）：列出 primary 與所有已試模型。
        let summary = turn
            .failures
            .iter()
            .map(|(n, c)| format!("{n}: {c}"))
            .collect::<Vec<_>>()
            .join(", ");
        Err(anyhow::anyhow!("all fallback models exhausted ({summary})"))
    }
}
/// 告知重試模組此模型之後是否還有 fallback 候選（FR-168-24）。
fn retry_scope(model: Arc<dyn Model>, has_next: bool) -> Arc<dyn Model> {
    if has_next { model.with_fallback_next().unwrap_or(model) } else { model }
}
#[cfg(test)]
mod tests;
mod mcp_permission;
#[cfg(test)]
mod permission_deny_instead_of_prompting_tests;
