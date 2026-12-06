use oh_my_moda_model::traits::{Model, Generation, ToolCall};
use oh_my_moda_model::error::http_status_of;
use crate::tool::Tool;
use oh_my_moda_config::settings::{PermissionMode, PermissionPrompts, Settings};
use std::collections::HashMap;
use std::sync::Arc;
use std::io::{IsTerminal, Write};
use serde_json::{json, Value};
use oh_my_moda_hooks::{Hooks, PreToolUseDecision, StopDecision};
use std::pin::Pin;
use std::future::Future;
use std::io::stderr;
use std::time::Duration;

/// Get a human-readable display name for a tool
fn get_tool_display_name(tool_name: &str) -> String {
    match tool_name {
        "bash" => "Bash".to_string(),
        "read" => "Read".to_string(),
        "write" => "Write".to_string(),
        "edit" => "Edit".to_string(),
        _ => tool_name.to_string(),
    }
}

/// True when stdin is a TTY whose ECHO flag is currently cleared. The
/// interactive session keeps ECHO enabled (D-018), so this normally returns
/// false and the kernel echoes the y/n answer line naturally.
fn stdin_echo_suspended() -> bool {
    if !std::io::stdin().is_terminal() {
        return false;
    }
    let mut t: libc::termios = unsafe { std::mem::zeroed() };
    let rc = unsafe { libc::tcgetattr(libc::STDIN_FILENO, &mut t) };
    rc == 0 && (t.c_lflag & libc::ECHO) == 0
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
// 權限規則不生效的警告由啟動路徑統一輸出（SettingsReport::warning_lines_once，
// 見 oh-my-moda-config::settings），此處不再重複，避免每條規則每次啟動出現兩行。

/// 權限閘門結果（SA-153）。
enum ToolPermission {
    /// 放行（含 BypassPermissions / Auto / allow 規則命中等）。
    Allow,
    /// 拒絕；字串為完整錯誤訊息（供 tool_result 回饋模型）。
    Deny(String),
    /// 需要互動詢問；字串為原因（附工具描述）。
    NeedsPrompt(String),
}

/// Build a tool-result `Generation`. When `is_error` is set, the message uses the
/// `\x00TOOL_CALL_ERROR:` sentinel so wire serialization marks it `is_error`.
fn tool_result_message(tool_call_id: &str, content: String, is_error: bool) -> Generation {
    let prefix = if is_error { "\x00TOOL_CALL_ERROR:" } else { "\x00TOOL_CALL_ID:" };
    Generation {
        usage: None,
        text: format!("{}{}\n{}", prefix, tool_call_id.clone(), content),
        tool_calls: Vec::new(),
    }
}

/// D-005: default maximum number of model↔tool iterations before the loop stops.
const DEFAULT_MAX_ITERATIONS: u32 = 10;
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
/// overrides the default of 10.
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


/// Get terminal width from COLUMNS environment variable, with fallback to 80.
fn terminal_width() -> usize {
    match std::env::var("COLUMNS") {
        Ok(val) => match val.trim().parse::<usize>() {
            Ok(n) if n > 0 => n,
            _ => 80,
        },
        Err(_) => 80,
    }
}

/// Get a human-readable description of what a tool call will do, truncated to fit in terminal.
fn get_tool_call_summary(tool_name: &str, tool_args: &Value) -> String {
    let desc = match tool_name {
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
    };

    // Truncate to terminal width minus space for the tool emoji and parentheses
    let max_width = terminal_width().saturating_sub(4); // ● XXX(...)
    truncate_str(&desc, max_width)
}

/// Determine if a tool call is readonly (can execute in plan mode)
fn is_readonly_tool(tool_name: &str, tool_args: &Value) -> bool {
    match tool_name {
        "read" => true, // Read tool is always readonly
        "glob" => true, // Glob tool is always readonly (file search)
        "grep" => true, // Grep tool is always readonly (file search)
        "fs" => {
            // For Fs tool, check if it's a read operation
            if let Some(operation) = tool_args.get("operation").and_then(|v| v.as_str()) {
                match operation {
                    "list" | "stat" | "read" => true, // Read-only operations
                    _ => false, // Write operations (write, create, delete, etc.)
                }
            } else {
                // Default to readonly if operation not specified (conservative approach)
                true
            }
        }
        _ => false, // All other tools are not readonly in plan mode
    }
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

/// Print tool call header: ● <tool_name>(<summary>)
fn print_tool_call_header(tool_name: &str, tool_args: &Value) {
    if !std::io::stdin().is_terminal() {
        return; // Only show in interactive mode
    }

    let display_name = get_tool_display_name(tool_name);
    let summary = get_tool_call_summary(tool_name, tool_args);

    // Use ● if UTF-8 is supported, otherwise fall back to *
    // For now, we'll assume UTF-8 is supported as per the requirements
    let header = format!("● {}({})", display_name, summary);
    let _ = stderr().write_all(header.as_bytes());
    let _ = stderr().write_all(b"\n");
    let _ = stderr().flush();
}

/// Print tool result summary: ⎿ <summary>
fn print_tool_result_summary(content: &str, is_error: bool) {
    if !std::io::stdin().is_terminal() {
        return; // Only show in interactive mode
    }

    let lines: Vec<&str> = content.lines().collect();
    let line_count = lines.len();

    if line_count == 0 {
        let summary = if is_error {
            "⎿ (error: no output)"
        } else {
            "⎿ (no output)"
        };
        let _ = stderr().write_all(summary.as_bytes());
        let _ = stderr().write_all(b"\n");
        let _ = stderr().flush();
        return;
    }

    let (display_lines, remaining) = if is_error {
        // For errors, show first 5 lines
        (&lines[..std::cmp::min(5, line_count)].to_vec(), line_count.saturating_sub(5))
    } else {
        // For normal output, show first 3 lines
        (&lines[..std::cmp::min(3, line_count)].to_vec(), line_count.saturating_sub(3))
    };

    let mut output = String::new();
    output.push_str("⎿ ");
    for (i, line) in display_lines.iter().enumerate() {
        if i > 0 {
            output.push_str("\n⎿ ");
        }
        output.push_str(line);
    }

    if remaining > 0 {
        output.push_str(&format!("\n⎿ … +{} lines", remaining));
    }

    let _ = stderr().write_all(output.as_bytes());
    let _ = stderr().write_all(b"\n");
    let _ = stderr().flush();
}

/// Show progress indicator with spinner and elapsed time
fn show_progress_indicator(duration: Duration) {
    if !std::io::stdin().is_terminal() {
        return; // Only show in interactive mode
    }

    const SPINNER_CHARS: [char; 8] = ['⠋', '⠙', '⠹', '⠸', '⠼', '⠴', '⠦', '⠧'];
    let elapsed = duration.as_secs();
    let spinner_index = (elapsed as usize) % SPINNER_CHARS.len();
    let spinner = SPINNER_CHARS[spinner_index];

    let progress_text = format!("{} {}s", spinner, elapsed);
    let _ = stderr().write_all(progress_text.as_bytes());
    let _ = stderr().write_all(b"\r");
    let _ = stderr().flush();
}

/// Check if we should show permission notifications based on mode and prompts
/// Returns true if we should show notifications (i.e., NOT in auto/accept/dontAsk mode)
fn should_show_permission_notification(mode: &PermissionMode, prompts: &PermissionPrompts) -> bool {
    matches!(mode, PermissionMode::Manual) ||
    matches!(mode, PermissionMode::AcceptEdits) ||
    matches!(mode, PermissionMode::Plan) ||
    matches!(mode, PermissionMode::BypassPermissions) ||
    (matches!(prompts, PermissionPrompts::User) && !matches!(mode, PermissionMode::DontAsk))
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
}

impl AgenticLoop {
    /// Create a new AgenticLoop with the given model, tools, and settings.
    pub fn new(
        model: Arc<dyn Model>,
        tools: HashMap<String, Arc<dyn Tool>>,
        settings: Arc<Settings>,
    ) -> Self {
        let hooks = Hooks::new(settings.as_ref().clone());
        Self {
            model,
            tools,
            settings,
            pending_tool_call_ids: Vec::new(),
            hooks,
            system_prompt: None,
            session_id: uuid::Uuid::new_v4().to_string(),
            history: Vec::new(),
            history_recorder: None,
            event_sink: None,
            include_partial_messages: false,
            event_model: None,
            render_tool_events: false,
        }
    }

    /// Check if a tool name matches a pattern (supporting wildcards)
    /// Pattern examples: "Bash", "Bash(git *)", "Edit", "*"
    fn tool_matches_pattern(tool_name: &str, pattern: &str) -> bool {
        // Handle exact match
        if pattern == tool_name {
            return true;
        }

        // Handle wildcard pattern like "Bash(git *)"
        if pattern.contains('(') && pattern.ends_with(')') {
            // Split into tool part and argument pattern
            let parts: Vec<&str> = pattern.splitn(2, '(').collect();
            if parts.len() == 2 {
                let tool_part = parts[0];
                let arg_pattern = &parts[1][..parts[1].len()-1]; // Remove trailing ')'

                // Check if tool part matches (could be exact or wildcard)
                let tool_matches = if tool_part == "*" {
                    true
                } else {
                    tool_part == tool_name
                };

                if tool_matches {
                    // For simplicity, we'll just check if the tool name matches the tool part
                    // A more sophisticated implementation would check the tool's arguments
                    // against the arg_pattern, but that's more complex and may not be needed
                    // for basic tool allowlisting
                    return true;
                }
            }
        }

        // Handle wildcard at end like "Bash*"
        if pattern.ends_with('*') {
            let prefix = &pattern[..pattern.len()-1];
            return tool_name.starts_with(prefix);
        }

        // Handle wildcard at start like "*tool"
        if pattern.starts_with('*') {
            let suffix = &pattern[1..];
            return tool_name.ends_with(suffix);
        }

        // Handle wildcard in middle like "Ba*sh"
        if pattern.contains('*') {
            // Simple implementation: split by * and check if tool_name contains all parts in order
            let parts: Vec<&str> = pattern.split('*').collect();
            if parts.is_empty() {
                return true;
            }

            let mut pos = 0;
            for part in parts {
                if part.is_empty() {
                    continue;
                }
                if let Some(found_pos) = tool_name[pos..].find(part) {
                    pos += found_pos + part.len();
                } else {
                    return false;
                }
            }
            return true;
        }

        false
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
        }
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
                    "tool_use_id": tool_call_id.clone(),
                    "content": content,
                    "is_error": is_error,
                }]
            },
            "session_id": session_id,
        }));
    }

    /// Record a tool result in history and emit the corresponding `user` event.
    fn push_tool_result(&mut self, messages: &mut Vec<Generation>, tool_call_id: &str, content: String, is_error: bool) {
        messages.push(tool_result_message(tool_call_id.clone(), content.clone(), is_error));
        self.record_tool_result(tool_call_id.clone(), &content);
        self.emit_tool_result_event(tool_call_id.clone(), &content, is_error);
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

    /// 權限閘門（SA-153）：評估規則 + 模式矩陣，回傳 Allow / Deny / NeedsPrompt。
    /// deny 規則在所有模式下生效（含 BypassPermissions，FR-153-05）；
    /// `fail_closed`（settings 解析失敗）時任何放行效果都會被鉗制（FR-153-12/15）。
    fn permission_gate(&self, tool_name: &str, tool_args: &Value) -> ToolPermission {
        let settings = &self.settings;
        let mapped = oh_my_moda_hooks::claude_tool_name(tool_name);
        let arg = main_tool_arg(tool_name, tool_args);
        let shown = match &arg {
            Some(a) => format!("{mapped}({a})"),
            None => mapped.clone(),
        };
        let cwd = std::env::current_dir().unwrap_or_else(|_| std::path::PathBuf::from("."));
        let home = std::env::var_os("HOME").map(std::path::PathBuf::from);

        // Tool allowlist/denylist checking (FR-013-01 through FR-013-06)
        // Check if tool is allowed based on --allowed-tools and --disallowed-tools
        if let Some(allowed_tools) = &settings.allowed_tools {
            // If allowlist is specified, tool must match at least one allowed pattern
            let mut is_allowed = false;
            for pattern in allowed_tools {
                if Self::tool_matches_pattern(tool_name, pattern) {
                    is_allowed = true;
                    break;
                }
            }
            if !is_allowed {
                // Tool not in allowlist
                return ToolPermission::Deny(format!(
                    "tool not in allowlist: {shown}"
                ));
            }
        }

        // Check if tool is denied based on --disallowed-tools
        if let Some(disallowed_tools) = &settings.disallowed_tools {
            for pattern in disallowed_tools {
                if Self::tool_matches_pattern(tool_name, pattern) {
                    return ToolPermission::Deny(format!(
                        "tool explicitly denied: {shown}"
                    ));
                }
            }
        }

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
        match oh_my_moda_config::permission::decide(
            settings.permissions.mode,
            settings.permissions.prompts,
            interactive,
            class,
            &rule,
            settings.permissions_fail_closed,
            settings.fail_closed_source.as_deref(),
            &shown,
        ) {
            oh_my_moda_config::permission::Decision::Allow => ToolPermission::Allow,
            oh_my_moda_config::permission::Decision::Deny { reason } => ToolPermission::Deny(reason),
            oh_my_moda_config::permission::Decision::Prompt { reason } => {
                ToolPermission::NeedsPrompt(reason)
            }
        }
    }

    /// Process a single tool call, handling permissions, hooks, and execution.
    /// Updates guard and tool_results as side effects.
    /// Returns the result string to use for message recording.
    /// Returns Err if the tool call should abort the loop due to no-progress detection.
    async fn process_tool_call(
        &mut self,
        tool_call: &ToolCall,
        tool_call_id: &str,
        hook_cwd: &str,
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
        match self.permission_gate(&tool_call.name, &tool_call.args) {
            ToolPermission::Deny(msg) => {
                guard.record(&tool_call.name, &tool_call.args, &format!("denied: {msg}"));
                if render_tool_events {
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

        // If we're in plan mode, don't execute
        if matches!(self.settings.permissions.mode, PermissionMode::Plan) {
            let plan_msg = format!("Tool {} execution planned (not executed due to plan mode)", tool_call.name);
            guard.record(&tool_call.name, &tool_call.args, "planned (not executed, plan mode)");
            if render_tool_events {
                crate::tool_render::render_tool_result(&plan_msg, false);
            }
            tool_results.push(plan_msg.clone());
            return Ok(plan_msg);
        }

        // Merge global arguments into tool call arguments
        let mut merged_args = tool_call.args.clone();
        if let Some(global_args) = arguments {
            if let Some(tool_args) = merged_args.as_object_mut() {
                if let Some(global_obj) = global_args.as_object() {
                    for (k, v) in global_obj {
                        tool_args.entry(k.clone()).or_insert_with(|| v.clone());
                    }
                }
            }
        }

        // PreToolUse hooks run before dispatch; a deny blocks execution entirely.
        let hook_cwd = std::env::current_dir()
            .map(|p| p.to_string_lossy().into_owned())
            .unwrap_or_default();
        match self.hooks.run_pre_tool_use(&tool_call.name, &merged_args, &self.session_id, &hook_cwd).await {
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

        // D-005: configurable iteration limit (OMMD_MAX_ITERATIONS, default 10)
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
                    match self.permission_gate(&tool_call.name, &tool_call.args) {
                        ToolPermission::Deny(msg) => {
                            guard.record(&tool_call.name, &tool_call.args, &format!("denied: {msg}"));
                            tool_results.push(msg.clone());
                            self.push_tool_result(&mut messages, &tool_call_id, msg, true);
                            continue;
                        }
                        ToolPermission::NeedsPrompt(reason) => {
                            // Check if we should show permission notifications based on mode and prompts
                            if should_show_permission_notification(&self.settings.permissions.mode, &self.settings.permissions.prompts) {
                                let description = format!(
                                    "{}：{}",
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
                                        tool_results.push(denied_msg.clone());
                                        self.push_tool_result(&mut messages, &tool_call_id, denied_msg, true);
                                        continue; // Skip the rest of the loop for this tool call
                                    }
                                }
                            } else {
                                // Minimize permission notifications: automatically deny in auto/accept/dontAsk mode
                                let denied_msg = format!("Permission denied (deny) for tool {}: {}", tool_call.name, format!(
                                    "{}：{}",
                                    self.get_tool_description(&tool_call.name, &tool_call.args),
                                    reason
                                ));
                                guard.record(&tool_call.name, &tool_call.args, &denied_msg);
                                tool_results.push(denied_msg.clone());
                                self.push_tool_result(&mut messages, &tool_call_id, denied_msg, true);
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
                            tool_results.push(plan_msg.clone());
                            self.push_tool_result(&mut messages, &tool_call_id, plan_msg, false);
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

                    // PreToolUse hooks run before dispatch; a deny blocks execution entirely.
                    let hook_cwd = std::env::current_dir()
                        .map(|p| p.to_string_lossy().into_owned())
                        .unwrap_or_default();
                    let result_string = match self.process_tool_call(
                        &tool_call,
                        &tool_call_id.clone(),
                        &hook_cwd,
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
                let hook_cwd = std::env::current_dir()
                    .map(|p| p.to_string_lossy().into_owned())
                    .unwrap_or_default();
                match self.hooks.run_stop(&self.session_id, &hook_cwd).await {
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

        Err(anyhow::anyhow!(
            "Agentic loop exceeded maximum iterations ({}).\nProgress so far ({} tool calls):\n{}\nNot completed: iteration limit of {} reached before the model produced a final answer; remaining work is unfinished.",
            guard.max_iterations,
            guard.progress.len(),
            guard.progress_summary(),
            guard.max_iterations
        ))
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

        // D-005: configurable iteration limit (OMMD_MAX_ITERATIONS, default 10)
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
                    match self.permission_gate(&tool_call.name, &tool_call.args) {
                        ToolPermission::Deny(msg) => {
                            guard.record(&tool_call.name, &tool_call.args, &format!("denied: {msg}"));
                            messages.push(tool_result_message(&tool_call_id, msg.clone(), true));
                            self.record_tool_result(&tool_call_id, &msg);
                            tool_results.push(msg.clone());
                            callback(format!("\x00TOOL_CALL_ERROR:{}\n{}", tool_call_id, msg)).await;
                            continue;
                        }
                        ToolPermission::NeedsPrompt(reason) => {
                            let description = format!(
                                "{}：{}",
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
                                    messages.push(tool_result_message(&tool_call_id, denied_msg.clone(), true));
                                    self.record_tool_result(&tool_call_id, &denied_msg);
                                    tool_results.push(denied_msg.clone());
                                    callback(format!("\x00TOOL_CALL_ERROR:{}\n{}", tool_call_id, denied_msg)).await;
                                    continue; // Skip the rest of the loop for this tool call
                                }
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

                    // PreToolUse hooks run before dispatch; a deny blocks execution entirely.
                    let hook_cwd = std::env::current_dir()
                        .map(|p| p.to_string_lossy().into_owned())
                        .unwrap_or_default();
                    let result_string = match self.process_tool_call(
                        &tool_call,
                        &tool_call_id.clone(),
                        &hook_cwd,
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
                let hook_cwd = std::env::current_dir()
                    .map(|p| p.to_string_lossy().into_owned())
                    .unwrap_or_default();
                match self.hooks.run_stop(&self.session_id, &hook_cwd).await {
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
mod tests {
    use super::*;
    use oh_my_moda_model::traits::{Generation, Model, ToolCall};
    use serde_json::{json, Value};
    use async_trait::async_trait;
    use std::collections::HashMap;
    use std::sync::Arc;
    use futures::{Stream, StreamExt};
    use std::pin::Pin;
    use std::any::Any;
    use std::sync::atomic::{AtomicUsize, Ordering};

    struct MockModel {
        responses: Vec<Generation>,
        call_count: AtomicUsize,
    }

    #[async_trait]
    impl Model for MockModel {
        async fn generate(
            &self,
            _prompt: &str,
            _tools: Option<Vec<Value>>,
        ) -> Result<Generation, anyhow::Error> {
            let idx = self.call_count.load(Ordering::Relaxed);
            if idx < self.responses.len() {
                let resp = self.responses[idx].clone();
                self.call_count.store(idx + 1, Ordering::Relaxed);
                Ok(resp)
            } else {
                // Default response if we run out of predefined responses
                Ok(Generation {
        usage: None,
                    text: "I'm not sure how to help with that.".to_string(),
                    tool_calls: Vec::new(),
                })
            }
        }

        async fn stream(
            &self,
            _prompt: &str,
            _tools: Option<Vec<Value>>,
        ) -> Result<
            Pin<Box<dyn Stream<Item = Result<oh_my_moda_model::traits::GenerationChunk, anyhow::Error>> + Send>>,
            anyhow::Error,
        > {
            // For simplicity, we'll just convert our generate response to a stream
            let generation = self.generate(_prompt, _tools).await?;
            let stream = futures::stream::once(async move { Ok(oh_my_moda_model::traits::GenerationChunk {
                text: Some(generation.text),
                tool_calls: Some(generation.tool_calls),
            }) });
            Ok(Box::pin(stream))
        }
    }

    // Simple test tool that returns a fixed response
    struct TestTool;

    #[async_trait]
    impl Tool for TestTool {
        fn name(&self) -> &'static str {
            "test_tool"
        }

        fn description(&self) -> &'static str {
            "A test tool for verification"
        }

        fn input_schema(&self) -> Value {
            json!({
                "type": "object",
                "properties": {
                    "input": {
                        "type": "string",
                        "description": "Input to process"
                    }
                },
                "required": ["input"]
            })
        }

        async fn invoke(&self, args: Value) -> Result<Value, anyhow::Error> {
        let input = args.get("input")
            .and_then(|v| v.as_str())
            .unwrap_or("default");
        Ok(json!({
            "result": format!("Processed: {}", input),
            "tool": "test_tool"
        }))
    }

    fn as_any(&self) -> &(dyn Any + 'static) {
        self
    }
    }

    #[tokio::test]
    async fn test_tool_calling_flow() {
        // Create a mock model that will:
        // 1. First call: return a tool call to test_tool
        // 2. Second call: return a final answer after seeing the tool result
        let mock_model = MockModel {
            responses: vec![
                // First response: ask to use the test tool
                Generation {
        usage: None,
                    text: "I'll use the test tool to process this input.".to_string(),
                    tool_calls: vec![ToolCall {
                        id: "call_1".to_string(),
                        name: "test_tool".to_string(),
                        args: json!({ "input": "hello world" }),
                    }],
                },
                // Second response: final answer after seeing tool result
                Generation {
        usage: None,
                    text: "The test tool processed 'hello world' and returned: Processed: hello world".to_string(),
                    tool_calls: Vec::new(),
                }
            ],
            call_count: AtomicUsize::new(0),
        };

        // Create agentic loop with mock model and test tool
        let mut tools = HashMap::new();
        tools.insert("test_tool".to_string(), Arc::new(TestTool) as Arc<dyn Tool>);

        // Create default settings with no permission prompts
        let mut settings_mut = Settings::default();
        settings_mut.permissions.mode = PermissionMode::DontAsk;
        let settings = Arc::new(settings_mut);

        let mut loop_ = AgenticLoop::new(Arc::new(mock_model), tools.clone(), settings.clone());

        // Run the agentic loop
        let result = loop_.run("Please use the test tool to process 'hello world'.".to_string(), None).await;

        // Verify the result
        assert!(result.is_ok());
        let final_text = result.unwrap();

        // Check that the final answer incorporates the tool result
        assert!(final_text.contains("Processed: hello world"));
        assert!(final_text.contains("test tool"));
    }

    fn gate_requires_prompt(g: &ToolPermission) -> bool {
        matches!(g, ToolPermission::NeedsPrompt(_))
    }
    fn gate_is_allow(g: &ToolPermission) -> bool {
        matches!(g, ToolPermission::Allow)
    }
    fn gate_is_deny(g: &ToolPermission) -> bool {
        matches!(g, ToolPermission::Deny(_))
    }

    fn loop_with_mode(mode: PermissionMode) -> AgenticLoop {
        let tools = HashMap::new();
        let mut settings = Settings::default();
        settings.permissions.mode = mode;
        let settings = Arc::new(settings);
        let mock_model = MockModel {
            responses: vec![Generation {
        usage: None,
                text: "Test response".to_string(),
                tool_calls: Vec::new(),
            }],
            call_count: AtomicUsize::new(0),
        };
        AgenticLoop::new(Arc::new(mock_model), tools, settings)
    }

    #[tokio::test]
    async fn test_permission_checking() {
        // SA-153 矩陣（預設無任何規則、無 fail-closed）：
        // Manual: 唯讀放行、其餘提示
        let loop_ = loop_with_mode(PermissionMode::Manual);
        assert!(gate_requires_prompt(&loop_.permission_gate("bash", &json!({"command": "ls /tmp"}))));
        assert!(gate_requires_prompt(&loop_.permission_gate("write", &json!({"path": "/tmp/x"}))));
        assert!(gate_is_allow(&loop_.permission_gate("read", &json!({"path": "/tmp/x"}))));

        // AcceptEdits: 唯讀／檔案編輯放行；fs 指令 cwd 內放行；其餘提示
        let loop_ = loop_with_mode(PermissionMode::AcceptEdits);
        assert!(gate_is_allow(&loop_.permission_gate("write", &json!({"path": "/tmp/x"}))));
        assert!(gate_is_allow(&loop_.permission_gate("edit", &json!({"path": "/tmp/x"}))));
        assert!(gate_is_allow(&loop_.permission_gate("read", &json!({"path": "/tmp/x"}))));
        assert!(gate_requires_prompt(&loop_.permission_gate("bash", &json!({"command": "curl http://example.com"}))));
        // cwd 內 fs 指令（mkdir/touch 等）自動放行
        let cwd = std::env::current_dir().unwrap();
        let fs_cmd = json!({"command": "mkdir -p ./sa153-test-dir"});
        assert!(gate_is_allow(&loop_.permission_gate("bash", &fs_cmd)), "fs 指令 cwd 內應放行（cwd={:?}）", cwd);

        // BypassPermissions: 全部放行（deny 規則除外——見規則測試）
        let loop_ = loop_with_mode(PermissionMode::BypassPermissions);
        assert!(gate_is_allow(&loop_.permission_gate("bash", &json!({"command": "rm -rf /"}))));
        assert!(gate_is_allow(&loop_.permission_gate("write", &json!({"path": "/tmp/x"}))));

        // DontAsk: 未命中 allow 一律拒絕
        let loop_ = loop_with_mode(PermissionMode::DontAsk);
        assert!(gate_is_deny(&loop_.permission_gate("bash", &json!({"command": "ls"}))));
        assert!(gate_is_deny(&loop_.permission_gate("write", &json!({"path": "/tmp/x"}))));

        // Plan: 唯讀放行；寫入類提示
        let loop_ = loop_with_mode(PermissionMode::Plan);
        assert!(gate_requires_prompt(&loop_.permission_gate("bash", &json!({"command": "ls"}))));
        assert!(gate_requires_prompt(&loop_.permission_gate("write", &json!({"path": "/tmp/x"}))));
        assert!(gate_is_allow(&loop_.permission_gate("read", &json!({"path": "/tmp/x"}))));

        // Auto: 全部放行（無 classifier）
        let loop_ = loop_with_mode(PermissionMode::Auto);
        assert!(gate_is_allow(&loop_.permission_gate("bash", &json!({"command": "ls"}))));
        assert!(gate_is_allow(&loop_.permission_gate("write", &json!({"path": "/tmp/x"}))));
    }

    #[tokio::test]
    async fn test_tool_description() {
        let mut tools = HashMap::new();
        let settings = Arc::new(Settings::default());
        let mock_model = MockModel {
            responses: vec![Generation {
        usage: None,
                text: "Test response".to_string(),
                tool_calls: Vec::new(),
            }],
            call_count: AtomicUsize::new(0),
        };
        let mut loop_ = AgenticLoop::new(Arc::new(mock_model), tools.clone(), settings.clone());

        // Test bash tool description
        let bash_args = json!({ "command": "ls -la" });
        let desc = loop_.get_tool_description("bash", &bash_args);
        assert_eq!(desc, "Execute bash command: ls -la");

        // Test write tool description
        let write_args = json!({ "path": "/tmp/test.txt" });
        let desc = loop_.get_tool_description("write", &write_args);
        assert_eq!(desc, "Write to file: /tmp/test.txt");

        // Test edit tool description
        let edit_args = json!({ "path": "/tmp/test.txt" });
        let desc = loop_.get_tool_description("edit", &edit_args);
        assert_eq!(desc, "Edit file: /tmp/test.txt");

        // Test unknown tool description
        let desc = loop_.get_tool_description("unknown_tool", &json!({}));
        assert_eq!(desc, "Execute tool: unknown_tool");
    }

    #[tokio::test]
    async fn test_permission_prompts_auto_approves() {
        let tools = HashMap::new();
        let mut settings = Settings::default();
        settings.permissions.prompts = PermissionPrompts::Auto;
        let settings = Arc::new(settings);
        let mock_model = MockModel {
            responses: vec![],
            call_count: AtomicUsize::new(0),
        };
        let loop_ = AgenticLoop::new(Arc::new(mock_model), tools, settings);

        // Auto target: prompt is answered without any stdin interaction
        assert!(loop_.prompt_permission("Execute bash command: ls").await.unwrap());
    }

    #[tokio::test]
    async fn test_permission_prompts_deny_denies() {
        let tools = HashMap::new();
        let mut settings = Settings::default();
        settings.permissions.prompts = PermissionPrompts::Deny;
        let settings = Arc::new(settings);
        let mock_model = MockModel {
            responses: vec![],
            call_count: AtomicUsize::new(0),
        };
        let loop_ = AgenticLoop::new(Arc::new(mock_model), tools, settings);

        // Deny target: prompt is denied without any stdin interaction
        assert!(!loop_.prompt_permission("Execute bash command: ls").await.unwrap());
    }

    // --- Hook integration tests (BOOT-3) ---

    fn hook_settings(event: &str, matcher: &str, command: &str) -> Settings {
        let mut settings = Settings::default();
        settings.permissions.mode = PermissionMode::DontAsk;
        settings.permissions.prompts = PermissionPrompts::Deny;
        // SA-153：DontAsk 未命中 allow 規則一律拒絕；此處需該工具先通過權限閘門，
        // 才能測試 hook 路徑，故允許 Bash 全部命令。
        settings.permissions.allow = vec!["Bash(*)".to_string()];
        settings.hooks.hooks.insert(
            event.to_string(),
            vec![oh_my_moda_config::settings::HookMatcher {
                matcher: matcher.to_string(),
                hooks: vec![oh_my_moda_config::settings::HookCommand {
                    kind: "command".to_string(),
                    command: command.to_string(),
                }],
            }],
        );
        settings
    }

    /// Test tool standing in for `bash`: counts invocations, takes a `command` arg.
    struct CountingTool {
        calls: std::sync::Arc<AtomicUsize>,
    }

    #[async_trait]
    impl Tool for CountingTool {
        fn name(&self) -> &'static str { "bash" }
        fn description(&self) -> &'static str { "Counts invocations" }
        fn input_schema(&self) -> Value {
            json!({ "type": "object", "properties": { "command": { "type": "string" } }, "required": ["command"] })
        }
        async fn invoke(&self, _args: Value) -> Result<Value, anyhow::Error> {
            self.calls.fetch_add(1, Ordering::SeqCst);
            Ok(json!({ "ok": true }))
        }
        fn as_any(&self) -> &(dyn Any + 'static) { self }
    }

    fn counting_tool_setup() -> (HashMap<String, Arc<dyn Tool>>, std::sync::Arc<AtomicUsize>) {
        let calls = std::sync::Arc::new(AtomicUsize::new(0));
        let mut tools = HashMap::new();
        tools.insert(
            "bash".to_string(),
            Arc::new(CountingTool { calls: calls.clone() }) as Arc<dyn Tool>,
        );
        (tools, calls)
    }

    fn tool_call_model(tool_name: &str, args: Value) -> MockModel {
        MockModel {
            responses: vec![
                Generation {
        usage: None,
                    text: "calling the tool".to_string(),
                    tool_calls: vec![ToolCall {
                        id: "call_1".to_string(),
                        name: tool_name.to_string(),
                        args,
                    }],
                },
                Generation {
        usage: None,
                    text: "done".to_string(),
                    tool_calls: Vec::new(),
                },
            ],
            call_count: AtomicUsize::new(0),
        }
    }

    #[tokio::test]
    async fn test_pre_tool_use_hook_allow_executes_tool() {
        let settings = Arc::new(hook_settings("PreToolUse", "*", "exit 0"));
        let (tools, calls) = counting_tool_setup();
        let mock_model = tool_call_model("bash", json!({"command": "git stash"}));

        let mut loop_ = AgenticLoop::new(Arc::new(mock_model), tools, settings);
        let result = loop_.run("go".to_string(), None).await;
        assert!(result.is_ok());
        assert_eq!(calls.load(Ordering::SeqCst), 1, "tool must execute when the hook allows");
    }

    #[tokio::test]
    async fn test_pre_tool_use_hook_deny_blocks_tool_execution() {
        // exit 2 -> fail-closed deny; tool must NOT execute; loop continues.
        let settings = Arc::new(hook_settings("PreToolUse", "*", "echo '已攔截' >&2; exit 2"));
        let (tools, calls) = counting_tool_setup();
        let mock_model = tool_call_model("bash", json!({"command": "git stash"}));

        let mut loop_ = AgenticLoop::new(Arc::new(mock_model), tools, settings);
        let result = loop_.run("go".to_string(), None).await;
        assert!(result.is_ok(), "loop continues after deny: {result:?}");
        assert_eq!(calls.load(Ordering::SeqCst), 0, "denied tool must not execute");
    }

    #[tokio::test]
    async fn test_pre_tool_use_hook_unexpected_failure_fails_closed() {
        // exit 1 -> treated as deny (fail-closed), not as allow.
        let settings = Arc::new(hook_settings("PreToolUse", "*", "exit 1"));
        let (tools, calls) = counting_tool_setup();
        let mock_model = tool_call_model("bash", json!({"command": "git stash"}));

        let mut loop_ = AgenticLoop::new(Arc::new(mock_model), tools, settings);
        let result = loop_.run("go".to_string(), None).await;
        assert!(result.is_ok());
        assert_eq!(calls.load(Ordering::SeqCst), 0, "failing hook must fail closed");
    }

    #[tokio::test]
    async fn test_pre_tool_use_hook_stdout_deny_json_blocks_tool() {
        let settings = Arc::new(hook_settings(
            "PreToolUse",
            "Bash",
            r#"echo '{"hookSpecificOutput":{"hookEventName":"PreToolUse","permissionDecision":"deny","permissionDecisionReason":"nope"}}'"#,
        ));
        let (tools, calls) = counting_tool_setup();
        let mock_model = tool_call_model("bash", json!({"command": "git stash"}));

        let mut loop_ = AgenticLoop::new(Arc::new(mock_model), tools, settings);
        let result = loop_.run("go".to_string(), None).await;
        assert!(result.is_ok());
        assert_eq!(calls.load(Ordering::SeqCst), 0);
    }

    #[tokio::test]
    async fn test_settings_deny_rule_blocks_tool() {
        // Settings deny rule (BOOT-3 A7): exact pattern match on the command arg
        let mut base = hook_settings("PreToolUse", "*", "exit 0");
        base.permissions.deny = vec!["Bash(git stash)".to_string()];
        let settings = Arc::new(base);
        let (tools, calls) = counting_tool_setup();
        let mock_model = tool_call_model("bash", json!({"command": "git stash"}));

        let mut loop_ = AgenticLoop::new(Arc::new(mock_model), tools, settings);
        let result = loop_.run("go".to_string(), None).await;
        assert!(result.is_ok());
        assert_eq!(calls.load(Ordering::SeqCst), 0, "deny rule must block the tool");
    }

    #[tokio::test]
    async fn test_settings_deny_rule_wins_over_auto_prompts() {
        // A7: deny wins even when permission prompts are auto.
        let mut base = hook_settings("PreToolUse", "*", "exit 0");
        base.permissions.prompts = PermissionPrompts::Auto;
        base.permissions.deny = vec!["Bash(git stash)".to_string()];
        let settings = Arc::new(base);
        let (tools, calls) = counting_tool_setup();
        let mock_model = tool_call_model("bash", json!({"command": "git stash"}));

        let mut loop_ = AgenticLoop::new(Arc::new(mock_model), tools, settings);
        let result = loop_.run("go".to_string(), None).await;
        assert!(result.is_ok());
        assert_eq!(calls.load(Ordering::SeqCst), 0, "deny rule must win over auto prompts");
    }

    #[tokio::test]
    async fn test_tool_invoke_failure_continues_loop() {
        // Tool invocation failure is reported to the model as an error tool_result; the loop continues.
        struct FailingTool;
        #[async_trait]
        impl Tool for FailingTool {
            fn name(&self) -> &'static str { "failing_tool" }
            fn description(&self) -> &'static str { "A tool that always fails" }
            fn input_schema(&self) -> Value {
                json!({ "type": "object", "properties": {}, "required": [] })
            }
            async fn invoke(&self, _args: Value) -> Result<Value, anyhow::Error> {
                Err(anyhow::anyhow!("Tool failed intentionally"))
            }
            fn as_any(&self) -> &(dyn Any + 'static) { self }
        }

        let mut tools = HashMap::new();
        tools.insert("failing_tool".to_string(), Arc::new(FailingTool) as Arc<dyn Tool>);
        let settings = Arc::new(Settings::default());
        let mock_model = tool_call_model("failing_tool", json!({}));

        let mut loop_ = AgenticLoop::new(Arc::new(mock_model), tools, settings);
        let result = loop_.run("go".to_string(), None).await;
        assert!(result.is_ok());
    }

    #[tokio::test]
    async fn test_unknown_tool_continues_loop() {
        let tools = HashMap::new();
        let settings = Arc::new(Settings::default());
        let mock_model = tool_call_model("non_existent_tool", json!({}));

        let mut loop_ = AgenticLoop::new(Arc::new(mock_model), tools, settings);
        let result = loop_.run("go".to_string(), None).await;
        assert!(result.is_ok());
    }

    #[test]
    fn test_permission_prompts_from_str_value() {
        assert_eq!(PermissionPrompts::from_str_value("user").unwrap(), PermissionPrompts::User);
        assert_eq!(PermissionPrompts::from_str_value("auto").unwrap(), PermissionPrompts::Auto);
        assert_eq!(PermissionPrompts::from_str_value("deny").unwrap(), PermissionPrompts::Deny);
        // Case-insensitive
        assert_eq!(PermissionPrompts::from_str_value("AUTO").unwrap(), PermissionPrompts::Auto);
        // Invalid value rejected with a helpful message
        let err = PermissionPrompts::from_str_value("bogus").unwrap_err();
        assert!(err.contains("bogus"));
        assert!(err.contains("user"));
        assert!(err.contains("auto"));
        assert!(err.contains("deny"));
    }


    #[test]
    fn format_messages_serializes_arguments_to_json_string() {
        let tools = HashMap::new();
        let settings = Arc::new(Settings::default());
        let mock_model = MockModel { responses: vec![], call_count: AtomicUsize::new(0) };
        let loop_ = AgenticLoop::new(Arc::new(mock_model), tools, settings);

        let messages = vec![Generation {
        usage: None,
            text: "calling tool".to_string(),
            tool_calls: vec![ToolCall {
                id: "call_1".to_string(),
                name: "test_tool".to_string(),
                args: json!({"path": "/tmp", "n": 3}),
            }],
        }];
        let out = loop_.format_messages_for_openai(&messages);
        let parsed: Value = serde_json::from_str(&out).expect("output must be valid JSON");
        let arguments = &parsed[0]["tool_calls"][0]["function"]["arguments"];
        assert!(arguments.is_string(), "arguments must be a JSON string, got: {arguments}");
        let round_tripped: Value = serde_json::from_str(arguments.as_str().unwrap()).unwrap();
        assert_eq!(round_tripped, json!({"path": "/tmp", "n": 3}));
    }

    #[test]
    fn format_messages_keeps_string_arguments_verbatim() {
        let tools = HashMap::new();
        let settings = Arc::new(Settings::default());
        let mock_model = MockModel { responses: vec![], call_count: AtomicUsize::new(0) };
        let loop_ = AgenticLoop::new(Arc::new(mock_model), tools, settings);

        let raw = "{\"already\":\"a json string\"}".to_string();
        let messages = vec![Generation {
        usage: None,
            text: "calling tool".to_string(),
            tool_calls: vec![ToolCall {
                id: "call_2".to_string(),
                name: "test_tool".to_string(),
                args: Value::String(raw.clone()),
            }],
        }];
        let out = loop_.format_messages_for_openai(&messages);
        let parsed: Value = serde_json::from_str(&out).expect("output must be valid JSON");
        let arguments = &parsed[0]["tool_calls"][0]["function"]["arguments"];
        assert_eq!(arguments.as_str().unwrap(), raw, "string args must not be double-encoded");
    }

    #[test]
    fn format_messages_with_system_prompt() {
        let tools = HashMap::new();
        let settings = Arc::new(Settings::default());
        let mock_model = MockModel { responses: vec![], call_count: AtomicUsize::new(0) };
        let mut loop_ = AgenticLoop::new(Arc::new(mock_model), tools, settings);
        loop_.system_prompt = Some("You are a helpful assistant.".to_string());

        let messages = vec![
            Generation {
        usage: None,
                text: "You are a helpful assistant.".to_string(),
                tool_calls: Vec::new(),
            },
            Generation {
        usage: None,
                text: "Hello, how are you?".to_string(),
                tool_calls: Vec::new(),
            },
        ];
        let out = loop_.format_messages_for_openai(&messages);
        let parsed: Value = serde_json::from_str(&out).expect("output must be valid JSON");
        assert_eq!(parsed[0]["role"], "system");
        assert_eq!(parsed[0]["content"], "You are a helpful assistant.");
        assert_eq!(parsed[1]["role"], "user");
        assert_eq!(parsed[1]["content"], "Hello, how are you?");
    }

    #[test]
    fn format_messages_without_system_prompt() {
        let tools = HashMap::new();
        let settings = Arc::new(Settings::default());
        let mock_model = MockModel { responses: vec![], call_count: AtomicUsize::new(0) };
        let loop_ = AgenticLoop::new(Arc::new(mock_model), tools, settings);

        let messages = vec![Generation {
        usage: None,
            text: "Hello, how are you?".to_string(),
            tool_calls: Vec::new(),
        }];
        let out = loop_.format_messages_for_openai(&messages);
        let parsed: Value = serde_json::from_str(&out).expect("output must be valid JSON");
        assert_eq!(parsed[0]["role"], "user");
        assert_eq!(parsed[0]["content"], "Hello, how are you?");
    }

    // --- D-005: no-progress detection & configurable iteration limit ---

    static ENV_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

    fn allow_bash_settings() -> Arc<Settings> {
        let mut s = Settings::default();
        s.permissions.mode = PermissionMode::DontAsk;
        s.permissions.allow = vec!["Bash(*)".to_string()];
        Arc::new(s)
    }

    fn repeated_tool_call_model(tool_name: &str, args: Value, repeats: usize) -> MockModel {
        let responses = (0..repeats)
            .map(|i| Generation {
                usage: None,
                text: format!("calling {i}"),
                tool_calls: vec![ToolCall {
                    id: format!("call_{i}"),
                    name: tool_name.to_string(),
                    args: args.clone(),
                }],
            })
            .collect();
        MockModel { responses, call_count: AtomicUsize::new(0) }
    }

    fn distinct_tool_call_model(tool_name: &str, n: usize) -> MockModel {
        let responses = (0..n)
            .map(|i| Generation {
                usage: None,
                text: format!("calling {i}"),
                tool_calls: vec![ToolCall {
                    id: format!("call_{i}"),
                    name: tool_name.to_string(),
                    args: json!({ "command": format!("echo {i}") }),
                }],
            })
            .collect();
        MockModel { responses, call_count: AtomicUsize::new(0) }
    }

    #[tokio::test]
    async fn test_no_progress_aborts_on_repeated_identical_tool_calls() {
        let _guard = ENV_LOCK.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        unsafe { std::env::remove_var("OMMD_MAX_ITERATIONS") };
        unsafe { std::env::remove_var("OMMD_NO_PROGRESS_LIMIT") };
        unsafe { std::env::set_var("OMMD_NO_PROGRESS_LIMIT", "3") };
        let (tools, calls) = counting_tool_setup();
        let mock_model = repeated_tool_call_model("bash", json!({"command": "find / -maxdepth 4"}), 10);
        let mut loop_ = AgenticLoop::new(Arc::new(mock_model), tools, allow_bash_settings());
        let err = loop_.run("go".to_string(), None).await.unwrap_err();
        let msg = err.to_string();
        assert!(msg.contains("no progress"), "msg: {msg}");
        assert!(msg.contains("bash"), "msg: {msg}");
        assert!(msg.contains("3 times"), "msg: {msg}");
        assert!(msg.contains("Progress so far"), "msg: {msg}");
        assert_eq!(calls.load(Ordering::SeqCst), 2, "third identical call must not execute");
    }

    #[tokio::test]
    async fn test_max_iterations_env_override_and_progress_summary() {
        let _guard = ENV_LOCK.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        unsafe { std::env::set_var("OMMD_MAX_ITERATIONS", "2") };
        unsafe { std::env::remove_var("OMMD_NO_PROGRESS_LIMIT") };
        let (tools, calls) = counting_tool_setup();
        let mock_model = distinct_tool_call_model("bash", 10);
        let mut loop_ = AgenticLoop::new(Arc::new(mock_model), tools, allow_bash_settings());
        let result = loop_.run("go".to_string(), None).await;
        unsafe { std::env::remove_var("OMMD_MAX_ITERATIONS") };
        let err = result.unwrap_err();
        let msg = err.to_string();
        assert!(msg.contains("maximum iterations (2)"), "msg: {msg}");
        assert!(msg.contains("Progress so far"), "msg: {msg}");
        assert!(msg.contains("echo 0"), "msg: {msg}");
        assert!(msg.contains("echo 1"), "msg: {msg}");
        assert!(msg.contains("Not completed"), "msg: {msg}");
        assert_eq!(calls.load(Ordering::SeqCst), 2);
    }

    #[tokio::test]
    async fn test_no_progress_limit_env_override() {
        let _guard = ENV_LOCK.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        unsafe { std::env::remove_var("OMMD_MAX_ITERATIONS") };
        unsafe { std::env::set_var("OMMD_NO_PROGRESS_LIMIT", "5") };
        let (tools, calls) = counting_tool_setup();
        let mock_model = repeated_tool_call_model("bash", json!({"command": "ls"}), 10);
        let mut loop_ = AgenticLoop::new(Arc::new(mock_model), tools, allow_bash_settings());
        let result = loop_.run("go".to_string(), None).await;
        unsafe { std::env::remove_var("OMMD_NO_PROGRESS_LIMIT") };
        let err = result.unwrap_err();
        let msg = err.to_string();
        assert!(msg.contains("5 times"), "msg: {msg}");
        assert!(msg.contains("bash"), "msg: {msg}");
        assert_eq!(calls.load(Ordering::SeqCst), 4, "5th identical call must not execute");
    }

    #[test]
    fn test_max_iterations_legacy_fallback_and_new_name_wins() {
        let _guard = ENV_LOCK.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        // 舊名後備：OMD_MAX_ITERATIONS 仍生效
        unsafe { std::env::remove_var("OMMD_MAX_ITERATIONS") };
        unsafe { std::env::set_var("OMD_MAX_ITERATIONS", "7") };
        assert_eq!(max_iterations(), 7);
        // 新舊同設：以新名為準
        unsafe { std::env::set_var("OMMD_MAX_ITERATIONS", "9") };
        assert_eq!(max_iterations(), 9);
        unsafe { std::env::remove_var("OMMD_MAX_ITERATIONS") };
        unsafe { std::env::remove_var("OMD_MAX_ITERATIONS") };
        assert_eq!(max_iterations(), DEFAULT_MAX_ITERATIONS);
    }

    // ── REQ-174: fallbackModel 鏈 ───────────────────────────────────────

    #[derive(Clone)]
    enum MockOutcome {
        Gen(Generation),
        Http(u16),
        Transport,
    }

    impl MockOutcome {
        fn text(s: &str) -> Self {
            MockOutcome::Gen(Generation {
                usage: None,
                text: s.to_string(),
                tool_calls: Vec::new(),
            })
        }
    }

    #[derive(Default)]
    struct FallbackWorld {
        calls: Vec<String>,
        plans: HashMap<String, std::collections::VecDeque<MockOutcome>>,
    }

    struct ScriptedModel {
        name: String,
        world: Arc<std::sync::Mutex<FallbackWorld>>,
    }

    impl ScriptedModel {
        fn new(name: &str, world: Arc<std::sync::Mutex<FallbackWorld>>) -> Arc<Self> {
            Arc::new(Self {
                name: name.to_string(),
                world,
            })
        }
    }

    #[async_trait]
    impl Model for ScriptedModel {
        async fn generate(
            &self,
            _prompt: &str,
            _tools: Option<Vec<Value>>,
        ) -> Result<Generation, anyhow::Error> {
            let outcome = {
                let mut world = self.world.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
                world.calls.push(self.name.clone());
                world
                    .plans
                    .get_mut(&self.name)
                    .and_then(|q| q.pop_front())
                    .unwrap_or_else(|| MockOutcome::text("default-ok"))
            };
            match outcome {
                MockOutcome::Gen(g) => Ok(g),
                MockOutcome::Http(status) => Err(anyhow::Error::new(oh_my_moda_model::error::HttpStatusError {
                    host: "mock.local".to_string(),
                    status,
                    snippet: "SECRET-BODY".to_string(),
                })),
                MockOutcome::Transport => Err(anyhow::anyhow!("connection refused")),
            }
        }

        async fn stream(
            &self,
            _prompt: &str,
            _tools: Option<Vec<Value>>,
        ) -> Result<
            Pin<Box<dyn Stream<Item = Result<oh_my_moda_model::traits::GenerationChunk, anyhow::Error>> + Send>>,
            anyhow::Error,
        > {
            Err(anyhow::anyhow!("ScriptedModel does not support stream"))
        }

        fn with_model(&self, model: &str) -> Option<Arc<dyn Model>> {
            Some(Arc::new(ScriptedModel {
                name: model.to_string(),
                world: self.world.clone(),
            }))
        }

        fn model_name(&self) -> Option<String> {
            Some(self.name.clone())
        }
    }

    fn fallback_world(plans: &[(&str, Vec<MockOutcome>)]) -> Arc<std::sync::Mutex<FallbackWorld>> {
        let mut world = FallbackWorld::default();
        for (name, outcomes) in plans {
            world
                .plans
                .insert(name.to_string(), outcomes.iter().cloned().collect());
        }
        Arc::new(std::sync::Mutex::new(world))
    }

    fn fallback_settings(chain: &[&str]) -> Arc<Settings> {
        let mut s = Settings::default();
        s.model.name = "primary".to_string();
        s.permissions.mode = PermissionMode::DontAsk;
        s.fallback_model = if chain.is_empty() {
            None
        } else {
            Some(chain.iter().map(|s| s.to_string()).collect())
        };
        Arc::new(s)
    }

    fn world_calls(world: &Arc<std::sync::Mutex<FallbackWorld>>) -> Vec<String> {
        world.lock().unwrap().calls.clone()
    }

    #[test]
    fn fallback_notice_format_is_single_line() {
        assert_eq!(
            format_fallback_notice("primary-x", "fb-a", 529),
            "notice: model-fallback from=primary-x to=fb-a reason=http_529"
        );
    }

    #[tokio::test]
    async fn fallback_529_switches_to_chain_entry() {
        // AC-174-01：primary 529 → 鏈上第一個模型接手
        let world = fallback_world(&[
            ("primary", vec![MockOutcome::Http(529)]),
            ("fb-a", vec![MockOutcome::text("from fb-a")]),
        ]);
        let model = ScriptedModel::new("primary", world.clone());
        let mut loop_ = AgenticLoop::new(model, HashMap::new(), fallback_settings(&["fb-a"]));
        let out = loop_.run("hi".to_string(), None).await.expect("fallback 應成功");
        assert!(out.contains("from fb-a"), "實際輸出: {out}");
        assert_eq!(world_calls(&world), vec!["primary".to_string(), "fb-a".to_string()]);
    }

    #[tokio::test]
    async fn fallback_two_hops_uses_last_entry() {
        // AC-174-02：primary 529、fb-a 529 → fb-b 成功（單次 run，單一 notice）
        let world = fallback_world(&[
            ("primary", vec![MockOutcome::Http(529)]),
            ("fb-a", vec![MockOutcome::Http(529)]),
            ("fb-b", vec![MockOutcome::text("from fb-b")]),
        ]);
        let model = ScriptedModel::new("primary", world.clone());
        let mut loop_ = AgenticLoop::new(model, HashMap::new(), fallback_settings(&["fb-a", "fb-b"]));
        let out = loop_.run("hi".to_string(), None).await.expect("第三個模型應成功");
        assert!(out.contains("from fb-b"));
        assert_eq!(
            world_calls(&world),
            vec!["primary".to_string(), "fb-a".to_string(), "fb-b".to_string()]
        );
    }

    #[tokio::test]
    async fn fallback_chain_exhausted_error_lists_models_and_status_without_body() {
        // AC-174-03：鏈耗盡 → 錯誤列出 primary 與已試模型＋HTTP status；不含 body；不 panic
        let world = fallback_world(&[
            ("primary", vec![MockOutcome::Http(529)]),
            ("fb-a", vec![MockOutcome::Http(503)]),
        ]);
        let model = ScriptedModel::new("primary", world.clone());
        let mut loop_ = AgenticLoop::new(model, HashMap::new(), fallback_settings(&["fb-a"]));
        let err = loop_.run("hi".to_string(), None).await.unwrap_err();
        let msg = err.to_string();
        assert!(msg.contains("all fallback models exhausted"), "實際: {msg}");
        assert!(msg.contains("primary"), "應列出 primary，實際: {msg}");
        assert!(msg.contains("fb-a"), "應列出 fb-a，實際: {msg}");
        assert!(msg.contains("529") && msg.contains("503"), "應列出各自狀態，實際: {msg}");
        assert!(!msg.contains("SECRET-BODY"), "錯誤不得含 body，實際: {msg}");
    }

    async fn assert_fallback_not_triggered(outcome: MockOutcome, label: &str) {
        let world = fallback_world(&[
            ("primary", vec![outcome]),
            ("fb-a", vec![MockOutcome::text("from fb-a")]),
        ]);
        let model = ScriptedModel::new("primary", world.clone());
        let mut loop_ = AgenticLoop::new(model, HashMap::new(), fallback_settings(&["fb-a"]));
        let _ = loop_.run("hi".to_string(), None).await;
        assert_eq!(
            world_calls(&world),
            vec!["primary".to_string()],
            "{label} 不應觸發 fallback"
        );
    }

    #[tokio::test]
    async fn fallback_not_triggered_on_401() {
        // AC-174-04
        assert_fallback_not_triggered(MockOutcome::Http(401), "401").await;
    }

    #[tokio::test]
    async fn fallback_not_triggered_on_403() {
        assert_fallback_not_triggered(MockOutcome::Http(403), "403").await;
    }

    #[tokio::test]
    async fn fallback_not_triggered_on_402() {
        assert_fallback_not_triggered(MockOutcome::Http(402), "402").await;
    }

    #[tokio::test]
    async fn fallback_not_triggered_on_429() {
        // AC-174-05
        assert_fallback_not_triggered(MockOutcome::Http(429), "429").await;
    }

    #[tokio::test]
    async fn fallback_not_triggered_on_transport() {
        // AC-174-06
        assert_fallback_not_triggered(MockOutcome::Transport, "transport").await;
    }

    #[tokio::test]
    async fn fallback_unset_preserves_original_error() {
        // AC-174-07：未設鏈 → 單次請求、原始錯誤原樣、無 fallback 行為
        let world = fallback_world(&[("primary", vec![MockOutcome::Http(529)])]);
        let model = ScriptedModel::new("primary", world.clone());
        let mut loop_ = AgenticLoop::new(model, HashMap::new(), fallback_settings(&[]));
        let err = loop_.run("hi".to_string(), None).await.unwrap_err();
        let msg = err.to_string();
        assert_eq!(msg, "model endpoint mock.local returned HTTP 529: SECRET-BODY");
        assert_eq!(world_calls(&world), vec!["primary".to_string()]);
    }

    #[tokio::test]
    async fn fallback_next_turn_starts_at_primary() {
        // AC-174-11：turn 範圍隔離；下一 turn 先以 primary 發出
        let world = fallback_world(&[
            ("primary", vec![MockOutcome::Http(529), MockOutcome::text("primary again")]),
            ("fb-a", vec![MockOutcome::text("from fb-a")]),
        ]);
        let model = ScriptedModel::new("primary", world.clone());
        let settings = fallback_settings(&["fb-a"]);
        let mut loop_ = AgenticLoop::new(model, HashMap::new(), settings);
        let first = loop_.run("one".to_string(), None).await.unwrap();
        assert!(first.contains("from fb-a"));
        let second = loop_.run("two".to_string(), None).await.unwrap();
        assert!(second.contains("primary again"));
        assert_eq!(
            world_calls(&world),
            vec!["primary".to_string(), "fb-a".to_string(), "primary".to_string()]
        );
    }

    #[tokio::test]
    async fn fallback_sticky_within_turn_across_tool_iterations() {
        // FR-174-07：同一 turn 內切換後黏著；後續 tool 迭代沿用鏈上模型
        let tool_call = Generation {
            usage: None,
            text: "calling tool".to_string(),
            tool_calls: vec![ToolCall {
                id: "call_1".to_string(),
                name: "test_tool".to_string(),
                args: json!({"input": "hello"}),
            }],
        };
        let world = fallback_world(&[
            ("primary", vec![MockOutcome::Http(529)]),
            ("fb-a", vec![MockOutcome::Gen(tool_call), MockOutcome::text("fb-a final")]),
        ]);
        let model = ScriptedModel::new("primary", world.clone());
        let mut tools = HashMap::new();
        tools.insert("test_tool".to_string(), Arc::new(TestTool) as Arc<dyn Tool>);
        let mut loop_ = AgenticLoop::new(model, tools, fallback_settings(&["fb-a"]));
        let out = loop_.run("hi".to_string(), None).await.expect("turn 應成功");
        assert!(out.contains("fb-a final"), "實際: {out}");
        assert_eq!(
            world_calls(&world),
            vec!["primary".to_string(), "fb-a".to_string(), "fb-a".to_string()]
        );
    }
}
