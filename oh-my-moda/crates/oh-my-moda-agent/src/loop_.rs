use oh_my_moda_model::traits::{Model, Generation, ToolCall};
use oh_my_moda_model::error::http_status_of;
use crate::tool::Tool;
use crate::tool::worktree_access;
mod merge_args;
use crate::classifier::{Classifier, ClassifierError, ClassifierVerdict, summarize_args};
use oh_my_moda_config::settings::{PermissionMode, PermissionPrompts, Settings};
use oh_my_moda_config::env;
use std::collections::HashMap;
use std::sync::Arc;
use std::io::{IsTerminal, Write};
use std::path::PathBuf;
use serde_json::{json, Value};
use oh_my_moda_hooks::{Hooks, PreToolUseDecision, StopDecision};
use std::pin::Pin;
use std::future::Future;

/// True when stdin is a TTY whose ECHO flag is currently cleared. The
/// interactive session keeps ECHO enabled (D-018), so this normally returns
/// false and the kernel echoes the y/n answer line naturally.
fn stdin_echo_suspended() -> bool {
    if !std::io::stdin().is_terminal() {
        return false;
    }
    #[cfg(unix)]
    {
        let mut t: libc::termios = unsafe { std::mem::zeroed() };
        let rc = unsafe { libc::tcgetattr(libc::STDIN_FILENO, &mut t) };
        rc == 0 && (t.c_lflag & libc::ECHO) == 0
    }
    // No termios on non-unix: assume echo is on (the interactive default, D-018).
    #[cfg(not(unix))]
    {
        false
    }
}

/// Main argument of a tool used for deny-rule pattern matching
/// (Bash→command, Write/Edit/Read→path). Other tools have no main argument.
fn main_tool_arg(tool_name: &str, args: &Value) -> Option<String> {
    let key = match tool_name {
        "bash" => "command",
        "write" | "edit" | "read" => "path",
        _ => return None,
    };
    args.get(key).and_then(Value::as_str).map(str::to_string)
}
// 權限規則警告由啟動路徑統一輸出（warning_lines_once），此處不重複（避免每條規則每次啟動出現兩行）。

/// Check if we should show permission notifications based on mode and prompts
/// Returns true if we should show notifications (i.e., NOT in auto/accept/dontAsk mode)
fn should_show_permission_notification(mode: &PermissionMode, prompts: &PermissionPrompts) -> bool {
    matches!(mode, PermissionMode::Manual) ||
    matches!(mode, PermissionMode::AcceptEdits) ||
    matches!(mode, PermissionMode::Plan) ||
    matches!(mode, PermissionMode::BypassPermissions) ||
    (matches!(prompts, PermissionPrompts::User) && !matches!(mode, PermissionMode::DontAsk))
}

/// Determines if a tool is read-only (does not modify state) for plan mode.
fn is_readonly_tool(tool_name: &str, args: &Value) -> bool {
    match tool_name {
        "read" => true,
        "webfetch" => true,
        "fs" => {
            // For fs tool, check the operation
            args.get("operation")
                .and_then(|v| v.as_str())
                .map(|op| op == "read" || op == "list")
                .unwrap_or(false)
        }
        "glob" => true,
        "grep" => true,
        _ => false,
    }
}

/// 權限閘門結果（SA-153）。
enum ToolPermission {
    /// 放行（含 BypassPermissions / Auto / allow 規則命中等）。
    Allow,
    /// 拒絕；字串為完整錯誤訊息（供 tool_result 回饋模型）。
    Deny(String),
    /// 需要互動詢問；字串為原因（附工具描述）。
    NeedsPrompt(String),
    /// 分類器失敗（fail-closed）：不可自動核准，互動時強制詢問、非互動時拒絕（FR-180-05）。
    ClassifierFailed(String),
}

/// Build a tool-result `Generation`. When `is_error` is set, the message uses the
/// `\x00TOOL_CALL_ERROR:` sentinel so wire serialization marks it `is_error`.
fn tool_result_message(tool_call_id: &str, content: String, is_error: bool) -> Generation {
    let prefix = if is_error { "\x00TOOL_CALL_ERROR:" } else { "\x00TOOL_CALL_ID:" };
    Generation {
        usage: None,
        text: format!("{}{}\n{}", prefix, tool_call_id, content),
        tool_calls: Vec::new(),
    }
}

/// D-005: default maximum number of model↔tool iterations before the loop stops.
const DEFAULT_MAX_ITERATIONS: u32 = 1000;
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

/// Iteration limit for the agentic loop. `OMMD_MAX_ITERATIONS` (integer ≥ 1; legacy `OMD_MAX_ITERATIONS` honored with a warning)
/// overrides the default of 1000.
fn max_iterations() -> u32 {
    parse_u32_env("OMMD_MAX_ITERATIONS", DEFAULT_MAX_ITERATIONS)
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
    max_iterations: u32,
    no_progress_limit: u32,
    progress: Vec<String>,
    last_signature: Option<String>,
    consecutive: u32,
}

impl LoopGuard {
    fn new() -> Self {
        Self {
            max_iterations: max_iterations(),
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
    /// Pending tool call IDs from the last assistant message, to be matched with tool result messages.
    pending_tool_call_ids: Vec<String>,
    /// Application settings
    pub settings: Arc<Settings>,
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
        Self {
            model,
            tools,
            settings,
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
        let mut content: Vec<serde_json::Value> = Vec::new();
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
        self.record_tool_result(tool_call_id, &content);
        self.emit_tool_result_event(tool_call_id, &content, is_error);
    }

    /// Append an entry to the session history file (if recording is enabled).
    fn record_history(&self, entry: crate::history::HistoryEntry) {
        if let Some(rec) = &self.history_recorder {
            rec.record(entry);
        }
    }

    /// Record an assistant message (with or without tool calls).
    fn record_assistant(&self, generation: &Generation) {
        self.record_history(crate::history::HistoryEntry::Assistant {
            text: generation.text.clone(),
            tool_calls: generation
                .tool_calls
                .iter()
                .map(|tc| crate::history::HistoryToolCall {
                    id: tc.id.clone(),
                    name: tc.name.clone(),
                    arguments: tc.args.clone(),
                })
                .collect(),
        });
    }

    /// Record a tool result message (keeps tool_use/tool_result pairs intact).
    fn record_tool_result(&self, tool_call_id: &str, content: &str) {
        self.record_history(crate::history::HistoryEntry::ToolResult {
            tool_call_id: tool_call_id.to_string(),
            content: content.to_string(),
        });
    }

    /// 權限閘門（SA-153）：評估規則 + 模式矩陣，回傳 Allow / Deny / NeedsPrompt / ClassifierFailed。
    /// deny 規則在所有模式下生效（含 BypassPermissions，FR-153-05）；
    /// `fail_closed`（settings 解析失敗）時任何放行效果都會被鉗制（FR-153-12/15）。
    ///
    /// Auto mode 下，規則矩陣放行後會進一步呼叫權限分類器（REQ-180）；分類器失敗時
    /// fail-closed（互動退回詢問、非互動拒絕），不靜默放行。
    async fn permission_gate(&self, tool_name: &str, tool_args: &Value) -> ToolPermission {
        let settings = &self.settings;
        let mapped = oh_my_moda_hooks::claude_tool_name(tool_name);
        let arg = main_tool_arg(tool_name, tool_args);
        let shown = match &arg {
            Some(a) => format!("{mapped}({a})"),
            None => mapped.clone(),
        };
        let cwd = std::env::current_dir().unwrap_or_else(|_| std::path::PathBuf::from("."));
        let home = std::env::var_os("HOME").map(std::path::PathBuf::from);

        // denyRead 軟檢查（FR-153-18 Phase 1）：僅 Bash、僅在 settings 可解析時生效；
        // fail-closed 由下方 decide() 的鉗制處理（settings 無法解析時一律拒絕，不會放行到這裡）。
        if tool_name == "bash" && !settings.permissions_fail_closed {
            if let Some(cmd) = tool_args.get("command").and_then(Value::as_str) {
                if let Some(hit) = oh_my_moda_config::permission::deny_read_hit(
                    cmd,
                    &settings.sandbox.filesystem.deny_read,
                    &cwd,
                    home.as_deref(),
                ) {
                    return ToolPermission::Deny(format!(
                        "permission denied by settings: {shown} matched sandbox.filesystem.denyRead (soft boundary, not OS-enforced): {hit}"
                    ));
                }
            }
        }

        let (mode, prompts) = oh_my_moda_config::permission_gate::apply_gate(settings.permissions.mode, settings.permissions.prompts, &settings.disable_bypass_gate, &settings.disable_auto_gate); // REQ-173: gate before decide()
        let rule = oh_my_moda_config::permission_rules::evaluate_rules(
            &settings.permissions.allow,
            &settings.permissions.ask,
            &settings.permissions.deny,
            &mapped,
            arg.as_deref(),
        );
        let class = oh_my_moda_config::permission::classify_tool(
            tool_name,
            tool_args,
            &cwd,
            home.as_deref(),
        );
        let interactive = std::io::stdin().is_terminal();
        // REQ-197-02：scratchpad 內路徑免權限提示（deny 規則仍優先）。
        let scratchpad_allow = crate::scratchpad::exempts_permission(self.scratchpad_dir.as_deref(), &rule, arg.as_deref());
        match oh_my_moda_config::permission::decide(
            mode,
            prompts,
            interactive,
            class,
            &rule,
            settings.permissions_fail_closed,
            settings.fail_closed_source.as_deref(),
            &shown,
        ) {
            oh_my_moda_config::permission::Decision::Deny { reason } => ToolPermission::Deny(reason),
            _ if scratchpad_allow => ToolPermission::Allow,
            oh_my_moda_config::permission::Decision::Allow => {
                // Auto mode：放行前必須經過權限分類器（REQ-180）。
                if matches!(mode, PermissionMode::Auto) {
                    return self.classifier_gate(tool_name, tool_args, &arg, interactive).await;
                }
                ToolPermission::Allow
            }
            oh_my_moda_config::permission::Decision::Prompt { reason } => {
                ToolPermission::NeedsPrompt(reason)
            }
        }
    }

    /// REQ-180：呼叫權限分類器對工具動作做出 allow/deny 判定。
    /// 分類器失敗時 fail-closed：互動回傳 `ClassifierFailed`（由呼叫端強制詢問或拒絕），
    /// 非互動回傳 `Deny`。錯誤訊息含模型名稱、失敗類別與指引（FR-180-06）。
    async fn classifier_gate(
        &self,
        tool_name: &str,
        tool_args: &Value,
        arg: &Option<String>,
        interactive: bool,
    ) -> ToolPermission {
        let settings = &self.settings;
        let classifier_model = settings
            .classifier_model()
            .unwrap_or_else(|| settings.model_name());
        let shown = match arg {
            Some(a) => format!("{tool_name}({a})"),
            None => tool_name.to_string(),
        };

        let classifier = match Classifier::new(settings) {
            Some(c) => c,
            None => {
                // 無法建構分類器（例如無端點/憑證）：fail-closed。
                return self.classifier_failed(
                    tool_name,
                    &classifier_model,
                    interactive,
                    &shown,
                    Some(ClassifierError::Other("classifier client could not be constructed".to_string())),
                );
            }
        };

        let args_summary = summarize_args(tool_args);
        let outcome = classifier.classify(tool_name, &args_summary, &self.session_id).await;

        match outcome.verdict {
            Some(ClassifierVerdict::Allow) => ToolPermission::Allow,
            Some(ClassifierVerdict::Deny) => ToolPermission::Deny(format!(
                "permission denied by classifier (model {classifier_model}): {shown}"
            )),
            None => {
                self.classifier_failed(tool_name, &classifier_model, interactive, &shown, outcome.error)
            }
        }
    }

    /// 組裝分類器失敗的 fail-closed 結果（FR-180-05 / FR-180-06）。
    ///
    /// 互動：回傳 `ClassifierFailed`，由 `process_tool_call`/`run_streaming` 強制詢問
    ///（絕不自動核准，即使用戶設 `prompts=auto`）；非互動：直接 `Deny`，
    /// 對應 `-p`/SDK 的 `is_error: true` + exit 1（REQ-124）。
    fn classifier_failed(
        &self,
        tool_name: &str,
        classifier_model: &str,
        interactive: bool,
        shown: &str,
        error: Option<ClassifierError>,
    ) -> ToolPermission {
        let category = match error {
            Some(ClassifierError::ModelNotFound) => "模型不存在",
            Some(ClassifierError::ServiceUnavailable) => "服務不可用",
            Some(ClassifierError::Timeout) => "逾時",
            Some(ClassifierError::ParseError) => "回應無法解析",
            Some(ClassifierError::Other(_)) | None => "其他失敗",
        };
        let guidance = "請指定一個可用的 moda 模型（CLAUDE_CODE_AUTO_MODE_MODEL），或移除該變數以改用主模型。";
        let detail = error.map(|e| e.to_string()).unwrap_or_else(|| "unknown".to_string());
        let msg = format!(
            "無法判定此動作的安全性（分類器模型：{classifier_model}）。失敗類別：{category}。{guidance} 動作：{shown}。錯誤：{detail}"
        );
        if interactive {
            ToolPermission::ClassifierFailed(msg)
        } else {
            ToolPermission::Deny(msg)
        }
    }

    /// Process a single tool call, handling permissions, hooks, and execution.
    /// Updates guard and tool_results as side effects.
    /// Returns the result string to use for message recording.
    /// Returns Err if the tool call should abort the loop due to no-progress detection.
    async fn process_tool_call(
        &mut self,
        tool_call: &ToolCall,
        _tool_call_id: &str,
        _hook_cwd: &str,
        arguments: Option<&Value>,
        guard: &mut LoopGuard,
        tool_results: &mut Vec<String>,
        render_tool_events: bool,
    ) -> Result<String, anyhow::Error> {

        // D-005: no-progress detection — abort before executing a
        // tool call identical (name + args) to the previous N-1 calls.
        if let Some(count) = guard.register_tool_call(&tool_call.name, &tool_call.args) {
            return Err(anyhow::anyhow!(
                "Agentic loop aborted: no progress detected — tool '{}' was called {} times consecutively with identical arguments; the repeated call was not executed.\nProgress so far ({} tool calls):\n{}\nNot completed: the model did not produce a final answer; inspect the progress above before retrying.",
                tool_call.name,
                count,
                guard.progress.len(),
                guard.progress_summary()
            ));
        }

        // FR-200-01: one header line per tool call, before any
        // permission prompt or execution.
        if render_tool_events {
            crate::tool_render::render_tool_call(&tool_call.name, &tool_call.args);
        }

        // SA-153：settings deny 優先序已併入 permission_gate（deny > ask > allow）。
        // Skip permission processing and rendering in auto mode per FR-200-05
        let permission_result = if !(self.settings.permissions.prompts == PermissionPrompts::Auto && render_tool_events) {
            Some(self.permission_gate(&tool_call.name, &tool_call.args).await)
        } else {
            // In auto mode with render_tool_events, we still need to check for denials
            // but we skip permission-related rendering
            Some(self.permission_gate(&tool_call.name, &tool_call.args).await)
        };

        if let Some(permission) = permission_result {
            match permission {
                ToolPermission::Deny(msg) => {
                    guard.record(&tool_call.name, &tool_call.args, &format!("denied: {msg}"));
                    if render_tool_events && !(self.settings.permissions.prompts == PermissionPrompts::Auto) {
                        crate::tool_render::render_tool_result(&msg, true);
                    }
                    tool_results.push(msg.clone());
                    return Ok(msg);
                }
                ToolPermission::NeedsPrompt(reason) => {
                    let description = format!(
                        "{}: {}",
                        self.get_tool_description(&tool_call.name, &tool_call.args),
                        reason
                    );
                    match self.prompt_permission(&description).await? {
                        true => {
                            // User granted permission, proceed with tool execution
                        }
                        false => {
                            // User denied permission
                            let denied_msg = format!("Permission denied (deny) for tool {}: {}", tool_call.name, description);
                            guard.record(&tool_call.name, &tool_call.args, &denied_msg);
                            if render_tool_events && !(self.settings.permissions.prompts == PermissionPrompts::Auto) {
                                crate::tool_render::render_tool_result(&denied_msg, true);
                            }
                            tool_results.push(denied_msg.clone());
                            return Ok(denied_msg);
                        }
                    }
                }
                ToolPermission::ClassifierFailed(msg) => {
                    // REQ-180 FR-180-05(c)：分類器失敗不可自動核准，不得放寬為放行。
                    // 互動時強制詢問使用者（略過 prompts=auto 的自動核准）；
                    // 非互動時已在 classifier_gate 中直接 Deny，此處不應達到。
                    let description = format!(
                        "{}: {}",
                        self.get_tool_description(&tool_call.name, &tool_call.args),
                        msg
                    );
                    match self.prompt_permission_force(&description).await? {
                        true => {
                            // User granted permission despite classifier failure; proceed.
                        }
                        false => {
                            let denied_msg = format!("Permission denied (deny) for tool {}: {}", tool_call.name, description);
                            guard.record(&tool_call.name, &tool_call.args, &denied_msg);
                            if render_tool_events {
                                crate::tool_render::render_tool_result(&denied_msg, true);
                            }
                            tool_results.push(denied_msg.clone());
                            return Ok(denied_msg);
                        }
                    }
                }
                ToolPermission::Allow => {}
            }
        }

        let merged_args = merge_args::merge_global_args(&tool_call.args, arguments);

        // REQ-189 FR-189-04/09：worktree 內部存取隔離（僅允許 worktree 內或 .worktreeinclude 路徑）。
        if let Some(deny_msg) = worktree_access::deny_message(&tool_call.name, &merged_args, &self.settings) {
            guard.record(&tool_call.name, &tool_call.args, &format!("denied: {deny_msg}"));
            if render_tool_events { crate::tool_render::render_tool_result(&deny_msg, true); }
            tool_results.push(deny_msg.clone());
            return Ok(deny_msg);
        }

        // PreToolUse hooks run before dispatch; a deny blocks execution entirely.
        let _hook_cwd = std::env::current_dir()
            .map(|p| p.to_string_lossy().into_owned())
            .unwrap_or_default();
        match self.hooks.run_pre_tool_use(&tool_call.name, &merged_args, &self.session_id, &_hook_cwd, self.scratchpad_dir.as_deref()).await {
            PreToolUseDecision::Allow => {}
            PreToolUseDecision::Deny(reason) => {
                let deny_msg = format!("Hook denied tool {}: {}", tool_call.name, reason);
                guard.record(&tool_call.name, &tool_call.args, &format!("denied by hook: {reason}"));
                if render_tool_events {
                    crate::tool_render::render_tool_result(&deny_msg, true);
                }
                tool_results.push(deny_msg.clone());
                return Ok(deny_msg);
            }
        }

        if let Some(tool) = self.tools.get(&tool_call.name) {
            // Execute the tool
            let tool_spinner = crate::tool_render::Spinner::start(
                render_tool_events,
                &crate::tool_render::display_name(&tool_call.name),
            );
            let invoke_result = match tool.invoke(merged_args).await {
                Ok(res) => (res, false),
                Err(e) => (json!({"error": format!("{:#}", e)}), true),
            };
            if let Some(spinner) = tool_spinner {
                spinner.stop().await;
            }
            let (result, is_error) = invoke_result;

            // Add tool result as a tool message
            let result_string = result.to_string();
            if render_tool_events {
                crate::tool_render::render_tool_result(&result_string, is_error);
            }
            guard.record(&tool_call.name, &tool_call.args, &if is_error { format!("error: {result_string}") } else { result_string.clone() });
            tool_results.push(format!("Tool {} executed", tool_call.name));
            Ok(result_string)
        } else {
            // Add error as a tool message
            let error_msg = format!("Tool {} not found", tool_call.name);
            guard.record(&tool_call.name, &tool_call.args, "tool not found");
            if render_tool_events {
                crate::tool_render::render_tool_result(&error_msg, true);
            }
            tool_results.push(error_msg.clone());
            Ok(error_msg)
        }
    }

    /// Get a human-readable description of what a tool call will do
    fn get_tool_description(&self, tool_name: &str, tool_args: &Value) -> String {
        match tool_name {
            "bash" => {
                if let Some(command) = tool_args.get("command").and_then(|v| v.as_str()) {
                    format!("Execute bash command: {}", command)
                } else {
                    "Execute bash command".to_string()
                }
            }
            "write" => {
                if let Some(path) = tool_args.get("path").and_then(|v| v.as_str()) {
                    format!("Write to file: {}", path)
                } else {
                    "Write to file".to_string()
                }
            }
            "edit" => {
                if let Some(path) = tool_args.get("path").and_then(|v| v.as_str()) {
                    format!("Edit file: {}", path)
                } else {
                    "Edit file".to_string()
                }
            }
            _ => format!("Execute tool: {}", tool_name),
        }
    }

    /// Prompt the user for permission to execute a tool
    async fn prompt_permission(&self, description: &str) -> Result<bool, anyhow::Error> {
        // Permission prompts target selects who answers the prompt.
        match self.settings.permissions.prompts {
            // FR-200-05: prompts=auto must not print a per-call approval line.
            PermissionPrompts::Auto => return Ok(true),
            // prompts=deny: refuse silently per call; the denial surfaces via the
            // tool result block (FR-200-02), not a separate notice line.
            PermissionPrompts::Deny => return Ok(false),
            PermissionPrompts::User => {}
        }

        // FR-153-02：非互動（stdin 不是 TTY）且 --permission-prompts user 時，
        // 首次需要權限的呼叫即以明確錯誤拒絕——不阻塞、不 EOF 迴圈。
        if !std::io::stdin().is_terminal() {
            eprintln!(
                "--permission-prompts user but stdin is not an interactive terminal; refusing the tool call that requires permission (fail-fast): {}",
                description
            );
            return Ok(false);
        }

        loop {
            // Prompt the user
            println!("\nPermission required for: {}", description);
            print!("Allow this action? [y/n]: ");
            let _ = std::io::stdout().flush();

            // Read user input
            let _ = std::io::stdout().flush();
            let read_result = tokio::task::spawn_blocking(move || -> std::io::Result<(usize, String)> {
                let mut input = String::new();
                let n = std::io::stdin().read_line(&mut input)?;
                Ok((n, input))
            }).await?;

            // EOF on stdin (non-interactive environments) defaults to deny.
            let input = match read_result {
                Ok((0, _)) => {
                    eprintln!("stdin closed; denying permission by default");
                    return Ok(false);
                }
                Ok((_, input)) => {
                    // When kernel ECHO is off (not the default since D-018),
                    // echo the answer line ourselves.
                    if stdin_echo_suspended() {
                        print!("{input}");
                        let _ = std::io::stdout().flush();
                    }
                    input.trim().to_lowercase()
                }
                Err(_) => return Ok(false),
            };

            match input.as_str() {
                "y" | "yes" => return Ok(true),
                "n" | "no" => return Ok(false),
                _ => {
                    println!("Please enter 'y' for yes or 'n' for no.");
                }
            }
        }
    }

    /// REQ-180 FR-180-05(a)：分類器失敗時的強制互動詢問。
    /// 與 `prompt_permission` 相同，但不檢查 `permissions.prompts`（不會因
    /// `prompts=auto` 自動核准，也不會因 `prompts=deny` 自動拒絕），確保
    /// 分類器失敗時 fail-closed、不靜默放行。非 TTY 時拒絕。
    async fn prompt_permission_force(&self, description: &str) -> Result<bool, anyhow::Error> {
        if !std::io::stdin().is_terminal() {
            eprintln!(
                "classifier failed and stdin is not an interactive terminal; denying the tool call: {}",
                description
            );
            return Ok(false);
        }

        loop {
            println!("\nClassifier could not determine safety. Permission required for: {}", description);
            print!("Allow this action? [y/n]: ");
            let _ = std::io::stdout().flush();

            let read_result = tokio::task::spawn_blocking(move || -> std::io::Result<(usize, String)> {
                let mut input = String::new();
                let n = std::io::stdin().read_line(&mut input)?;
                Ok((n, input))
            }).await?;

            let input = match read_result {
                Ok((0, _)) => {
                    eprintln!("stdin closed; denying permission by default");
                    return Ok(false);
                }
                Ok((_, input)) => {
                    if stdin_echo_suspended() {
                        print!("{input}");
                        let _ = std::io::stdout().flush();
                    }
                    input.trim().to_lowercase()
                }
                Err(_) => return Ok(false),
            };

            match input.as_str() {
                "y" | "yes" => return Ok(true),
                "n" | "no" => return Ok(false),
                _ => {
                    println!("Please enter 'y' for yes or 'n' for no.");
                }
            }
        }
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
                let mut role = "user";  // Default to user role
                let mut content = msg.text.clone();
                if let Some(rest) = msg.text.strip_prefix(crate::history::TRUNCATION_MARKER_PREFIX) {
                    // Truncation marker (REQ-010): surface as a system message, never as user/assistant
                    role = "system";
                    content = rest.to_string();
                } else if i == 0 && self.system_prompt.is_some() {
                    // First message is system prompt (only when self.system_prompt is set)
                    role = "system";
                }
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
        usage: None,
                text: system_prompt.clone(),
                tool_calls: Vec::new(),
            });
        }

        // REQ-010: inject resumed history between the system prompt and the
        // current user input. The marker (if any) rides along as a system-role
        // generation (see format_messages_for_openai).
        if !self.history.is_empty() {
            messages.extend(std::mem::take(&mut self.history));
        }

        // Add user prompt
        messages.push(Generation {
        usage: None,
            text: prompt.clone(),
            tool_calls: Vec::new(),
        });
        self.record_history(crate::history::HistoryEntry::User { text: prompt });

        // D-005: configurable iteration limit (OMMD_MAX_ITERATIONS, default 1000)
        // plus no-progress detection via LoopGuard.
        let mut guard = LoopGuard::new();
        let max_iterations = guard.max_iterations;
        // Number of times a Stop hook has blocked the session end. Handoff caps this at 2.
        let mut stop_blocks: u32 = 0;
        // REQ-174：turn 範圍的 fallback 狀態；每次 run/run_streaming 重建（FR-174-08）。
        let mut turn_fallback = TurnFallback::default();
        for _ in 0..max_iterations {
            // Format messages for the model API
            let formatted_prompt = self.format_messages_for_openai(&messages);
            let _hook_cwd = std::env::current_dir()
                .map(|p| p.to_string_lossy().into_owned())
                .unwrap_or_default();

            // Collect tool definitions for the model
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

            // Generate a response from the model with tool definitions.
            // An event sink registered via SA-012 streams raw model SSE events
            // (wrapped as `stream_event` when enabled); REQ-174 wraps the call
            // in the fallback-model chain (5xx-only switching).
            if env::lookup_env("OMMD_DEBUG").is_some() {
                let tool_names: Vec<String> = self.tools.keys().cloned().collect();
                eprintln!("ommd: tools: [{}]", tool_names.join(", "));
            }
            let model_spinner =
                crate::tool_render::Spinner::start(self.render_tool_events, "Thinking");
            let gen_result = self
                .generate_with_fallback(&formatted_prompt, &tool_definitions, &mut turn_fallback)
                .await;
            if let Some(spinner) = model_spinner {
                spinner.stop().await;
            }
            let generation = gen_result?;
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
                messages.push(Generation {
        usage: None,
                    text: generation.text.clone(),
                    tool_calls: generation.tool_calls.clone(),
                });
                self.record_assistant(&generation);
                self.pending_tool_call_ids = generation.tool_calls.iter().map(|tc| tc.id.clone()).collect();

                let mut tool_results = Vec::new();
                for tool_call in generation.tool_calls {
                    let tool_call_id = self.pending_tool_call_ids.remove(0);
                    let hook_cwd = std::env::current_dir()
                        .map(|p| p.to_string_lossy().into_owned())
                        .unwrap_or_default();
                    let result_string = match self.process_tool_call(
                        &tool_call,
                        &tool_call_id.clone(),
                        &_hook_cwd,
                        arguments.as_ref(),
                        &mut guard,
                        &mut tool_results,
                        self.render_tool_events,
                    ).await {
                        Ok(result) => result,
                        Err(e) => return Err(e),
                    };
                    let is_error = result_string.starts_with("exit code: ") ||
                                   result_string.contains("Error") ||
                                   result_string.contains("error:");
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
        usage: None,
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

        // FR-196-05: graceful wrap-up - inject convergence prompt before terminating
        let convergence_prompt = "\n\n你已達到最大迭代次數限制。請總結：\n1. 已完成的項目\n2. 未完成的項目\n3. 建議的下一步行動\n請提供簡潔的回應。".to_string();

        // Add the convergence prompt as a user message
        messages.push(Generation {
            usage: None,
            text: convergence_prompt.clone(),
            tool_calls: Vec::new(),
        });

        // Format messages for the model API one last time
        let formatted_prompt = self.format_messages_for_openai(&messages);

        // Collect tool definitions for the model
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

        // Generate a response from the model with the convergence prompt
        if env::lookup_env("OMMD_DEBUG").is_some() {
            let tool_names: Vec<String> = self.tools.keys().cloned().collect();
            eprintln!("ommd: tools: [{}]", tool_names.join(", "));
        }
        let model_spinner =
            crate::tool_render::Spinner::start(self.render_tool_events, "Thinking");
        let gen_result = self
            .generate_with_fallback(&formatted_prompt, &tool_definitions, &mut turn_fallback)
            .await;
        if let Some(spinner) = model_spinner {
            spinner.stop().await;
        }
        // FR-196-03/06: the wrap-up does not turn an exhausted run into a
        // success — the run still ends with the max-iterations error (non-zero
        // exit, `error_max_turns` in json/stream-json), now carrying the
        // wrap-up text. NFR-196-03: no second wrap-up; tool calls in the
        // wrap-up turn are ignored (OQ-2c) and a failed wrap-up request keeps
        // the max-iterations error instead of masking it.
        let wrap_up = match gen_result {
            Ok(generation) => {
                if !generation.tool_calls.is_empty() {
                    eprintln!(
                        "warning: ignored {} tool call(s) in the max-iterations wrap-up turn",
                        generation.tool_calls.len()
                    );
                }
                let text_only = Generation {
                    usage: None,
                    text: generation.text,
                    tool_calls: Vec::new(),
                };
                self.record_assistant(&text_only);
                text_only.text
            }
            Err(e) => format!("(wrap-up unavailable: {e})"),
        };

        Err(anyhow::anyhow!(
            "Agentic loop exceeded maximum iterations ({}).\nProgress so far ({} tool calls):\n{}\nNot completed: iteration limit of {} reached before the model produced a final answer; remaining work is unfinished.\nWrap-up:\n{}",
            guard.max_iterations,
            guard.progress.len(),
            guard.progress_summary(),
            guard.max_iterations,
            wrap_up
        ))
    }

    /// Run the agentic loop with streaming output via callback.
    /// This function will continue to call the model and execute tools until the model returns a final answer.
    /// The `callback` function is called with each chunk of output as it's generated.
    /// The `arguments` parameter provides default arguments that are merged into every tool call.
    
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
        usage: None,
                text: system_prompt.clone(),
                tool_calls: Vec::new(),
            });
        }

        // REQ-010: inject resumed history between the system prompt and the
        // current user input. The marker (if any) rides along as a system-role
        // generation (see format_messages_for_openai).
        if !self.history.is_empty() {
            messages.extend(std::mem::take(&mut self.history));
        }

        // Add user prompt
        messages.push(Generation {
        usage: None,
            text: prompt.clone(),
            tool_calls: Vec::new(),
        });
        self.record_history(crate::history::HistoryEntry::User { text: prompt.clone() });

        // D-005: configurable iteration limit (OMMD_MAX_ITERATIONS, default 1000)
        // plus no-progress detection via LoopGuard.
        let mut guard = LoopGuard::new();
        let max_iterations = guard.max_iterations;
        // Number of times a Stop hook has blocked the session end. Handoff caps this at 2.
        let mut stop_blocks: u32 = 0;
        // REQ-174：turn 範圍的 fallback 狀態；每次 run/run_streaming 重建（FR-174-08）。
        let mut turn_fallback = TurnFallback::default();
        for _ in 0..max_iterations {
            // Format messages for the model API
            let formatted_prompt = self.format_messages_for_openai(&messages);
            let _hook_cwd = std::env::current_dir()
                .map(|p| p.to_string_lossy().into_owned())
                .unwrap_or_default();

            // Collect tool definitions for the model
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

            // Generate a response from the model with tool definitions (REQ-174 fallback chain).
            let model_spinner =
                crate::tool_render::Spinner::start(self.render_tool_events, "Thinking");
            let gen_result = self
                .generate_with_fallback(&formatted_prompt, &tool_definitions, &mut turn_fallback)
                .await;
            if let Some(spinner) = model_spinner {
                spinner.stop().await;
            }
            let generation = gen_result?;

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
                messages.push(Generation {
        usage: None,
                    text: generation.text.clone(),
                    tool_calls: generation.tool_calls.clone(),
                });
                self.record_assistant(&generation);
                self.pending_tool_call_ids = generation.tool_calls.iter().map(|tc| tc.id.clone()).collect();

                let mut tool_results = Vec::new();
                for tool_call in generation.tool_calls {
                    let tool_call_id = self.pending_tool_call_ids.remove(0);
                    // D-005: no-progress detection — abort before executing a
                    // tool call identical (name + args) to the previous N-1 calls.
                    if let Some(count) = guard.register_tool_call(&tool_call.name, &tool_call.args) {
                        return Err(anyhow::anyhow!(
                            "Agentic loop aborted: no progress detected — tool '{}' was called {} times consecutively with identical arguments; the repeated call was not executed.\nProgress so far ({} tool calls):\n{}\nNot completed: the model did not produce a final answer; inspect the progress above before retrying.",
                            tool_call.name,
                            count,
                            guard.progress.len(),
                            guard.progress_summary()
                        ));
                    }
                    // SA-153：settings deny 優先序已併入 permission_gate（deny > ask > allow）。
                    match self.permission_gate(&tool_call.name, &tool_call.args).await {
                        ToolPermission::Deny(msg) => {
                            guard.record(&tool_call.name, &tool_call.args, &format!("denied: {msg}"));
                            messages.push(tool_result_message(&tool_call_id, msg.clone(), true));
                            self.record_tool_result(&tool_call_id, &msg);
                            tool_results.push(msg.clone());
                            callback(format!("\x00TOOL_CALL_ERROR:{}\n{}", tool_call_id, msg)).await;
                            continue;
                        }
                        ToolPermission::ClassifierFailed(msg) => {
                            // REQ-180 FR-180-05：分類器失敗 fail-closed，不得自動核准。
                            let description = format!(
                                "{}: {}",
                                self.get_tool_description(&tool_call.name, &tool_call.args),
                                msg
                            );
                            let granted = if should_show_permission_notification(
                                &self.settings.permissions.mode,
                                &self.settings.permissions.prompts,
                            ) {
                                self.prompt_permission_force(&description).await?
                            } else {
                                false
                            };
                            if granted {
                                // proceed with execution below
                            } else {
                                let denied_msg = format!("Permission denied (deny) for tool {}: {}", tool_call.name, description);
                                guard.record(&tool_call.name, &tool_call.args, &denied_msg);
                                messages.push(tool_result_message(&tool_call_id, denied_msg.clone(), true));
                                self.record_tool_result(&tool_call_id, &denied_msg);
                                tool_results.push(denied_msg.clone());
                                callback(format!("\x00TOOL_CALL_ERROR:{}\n{}", tool_call_id, denied_msg)).await;
                                continue;
                            }
                        }
                        ToolPermission::NeedsPrompt(reason) => {
                            // Check if we should show permission notifications based on mode and prompts
                            if should_show_permission_notification(&self.settings.permissions.mode, &self.settings.permissions.prompts) {
                                // 詢問交給 process_tool_call()（先顯示工具標頭再詢問，FR-200-01）；這裡再問一次會讓使用者被問兩次、
                                // 只回一次 y 就卡住（ac200_07；DEVELOP-REGRESS-37237a7）。
                            } else {
                                // Minimize permission notifications: automatically deny in auto/accept/dontAsk mode
                                let denied_msg = format!("Permission denied (deny) for tool {}: {}", tool_call.name, format!(
                                    "{}：{}",
                                    self.get_tool_description(&tool_call.name, &tool_call.args),
                                    reason
                                ));
                                guard.record(&tool_call.name, &tool_call.args, &denied_msg);
                                messages.push(tool_result_message(&tool_call_id, denied_msg.clone(), true));
                                self.record_tool_result(&tool_call_id, &denied_msg);
                                tool_results.push(denied_msg.clone());
                                callback(format!("\x00TOOL_CALL_ERROR:{}\n{}", tool_call_id, denied_msg)).await;
                                continue; // Skip the rest of the loop for this tool call
                            }
                        }
                        ToolPermission::Allow => {}
                    }

                    // If we're in plan mode, handle readonly vs non-readonly tools
                    if matches!(self.settings.permissions.mode, PermissionMode::Plan) {
                        if is_readonly_tool(&tool_call.name, &tool_call.args) {
                            // Execute readonly tools normally
                        } else {
                            // For non-readonly tools, return structured placeholder
                            let plan_msg = format!("tool \"{}\" not executed: plan mode — present the plan via ExitPlanMode for approval", tool_call.name);
                            guard.record(&tool_call.name, &tool_call.args, "planned (not executed, plan mode)");
                            messages.push(tool_result_message(&tool_call_id, plan_msg.clone(), false));
                            self.record_tool_result(&tool_call_id, &plan_msg);
                            tool_results.push(plan_msg.clone());
                            callback(format!("\x00TOOL_CALL_ID:{}\n{}", tool_call_id, plan_msg)).await;
                            continue;
                        }
                    }

                    // Merge global arguments into tool call arguments
                    let mut merged_args = tool_call.args.clone();
                    if let Some(global_args) = &arguments {
                        if let Some(tool_args) = merged_args.as_object_mut() {
                            if let Some(global_obj) = global_args.as_object() {
                                for (k, v) in global_obj {
                                    tool_args.entry(k.clone()).or_insert_with(|| v.clone());
                                }
                            }
                        }
                    }

                    let result_string = match self.process_tool_call(
                        &tool_call,
                        &tool_call_id.clone(),
                        &_hook_cwd,
                        arguments.as_ref(),
                        &mut guard,
                        &mut tool_results,
                        self.render_tool_events,
                    ).await {
                        Ok(result) => result,
                        Err(e) => return Err(e),
                    };
                    let is_error = result_string.starts_with("exit code: ") ||
                                   result_string.contains("Error") ||
                                   result_string.contains("error:") ||
                                   result_string.starts_with("Permission denied") ||
                                   result_string.contains("Hook denied") ||
                                   result_string == "Tool not found" ||
                                   result_string.contains("denied:") ||
                                   result_string.contains("planned (not executed, plan mode)");
                    let prefix = if is_error { "\x00TOOL_CALL_ERROR:" } else { "\x00TOOL_CALL_ID:" };
                    messages.push(tool_result_message(&tool_call_id.clone(), result_string.clone(), is_error));
                    self.record_tool_result(&tool_call_id.clone(), &result_string);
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
                            usage: None,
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
        Err(anyhow::anyhow!(
            "Agentic loop exceeded maximum iterations ({}).\nProgress so far ({} tool calls):\n{}\nNot completed: iteration limit of {} reached before the model produced a final answer; remaining work is unfinished.",
            guard.max_iterations,
            guard.progress.len(),
            guard.progress_summary(),
            guard.max_iterations
        ))
    }
    /// primary 模型名：優先取模型實例回報的名稱，退到 settings 解析結果。
    fn primary_model_name(&self) -> String {
        self.model
            .model_name()
            .unwrap_or_else(|| self.settings.model_name())
    }

    /// 呼叫單一模型一次。事件 sink 已註冊（SA-012）時走 `generate_with_events`
    /// 串出 raw events；否則用一般 `generate`。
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
            model.generate(formatted_prompt, Some(tool_definitions.to_vec())).await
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
        for (name, model, chain_index) in candidates {
            let Some(model) = model else {
                turn.failures.push((name.clone(), "model switch unsupported".to_string()));
                continue;
            };
            match self.generate_once(&model, formatted_prompt, tool_definitions).await {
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
                Err(err) => match http_status_of(&err) {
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
                },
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

#[cfg(test)]
mod tests;
