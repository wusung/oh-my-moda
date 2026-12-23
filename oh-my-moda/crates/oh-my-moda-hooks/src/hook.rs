//! Claude Code-compatible hook execution.
//!
//! Supported events: `PreToolUse`, `Stop` and `Interrupt`.
//!
//! # Matcher semantics
//! A hook group's `matcher` is a regular expression applied with **search**
//! semantics to the (Claude Code mapped) tool name — `Write|Edit` matches
//! `Edit`, `*` or a missing matcher matches everything. An invalid regex is
//! reported on stderr and the group matches nothing. Matchers only apply to
//! `PreToolUse`; `Stop` hooks always run.
//!
//! # PreToolUse
//! The hook receives this JSON on stdin:
//! `{"hook_event_name":"PreToolUse","tool_name":...,"tool_input":{...},"session_id":"...","cwd":"..."}`
//! (`tool_input` uses Claude Code's field names, see `hook/tool_input.rs`).
//!
//! Decision protocol (per hook command, in settings order):
//! - exit 0, stdout without a JSON decision → allow (next hook runs);
//! - exit 0, stdout containing
//!   `{"hookSpecificOutput":{"hookEventName":"PreToolUse","permissionDecision":"deny","permissionDecisionReason":"..."}}`
//!   → deny, the reason is used as the tool_result for the tool_use;
//! - exit 2 → deny, stderr is the reason;
//! - failure (any other non-zero exit, spawn failure, timeout, or a JSON
//!   `permissionDecision` outside `allow|deny|ask|defer`) → non-blocking like
//!   Claude Code (D-075, REQ-145 FR-145-02): the next hook runs and the failure
//!   is returned in [`PreToolUseOutcome::failures`] for the caller to display.
//!   It is never sent to the model, and nothing is printed here.
//!   With `"onFailure": "block"` on the hook the failure denies the call instead,
//!   see `hook/failure.rs` (SA-311). `Stop` and `Interrupt` ignore `onFailure`.
//!
//! # Stop
//! The hook receives `{"hook_event_name":"Stop","session_id":"...","cwd":"..."}`.
//! - exit 2, or stdout with `{"decision":"block","reason":"..."}` → block;
//!   `reason` is fed back to the model as a user message (caller enforces the
//!   retry cap).
//! - any other non-zero exit → a warning is printed to stderr and the stop is allowed.
//! - exit 0 without a block decision → allow.
//!
//! # HTTP hooks
//! `"type": "http"` hooks POST the same JSON and answer with the same JSON decisions, see `http.rs`.
//!
//! # Timeout
//! Each hook's `timeout` (seconds) overrides the event/type default, see `hook/timeout.rs`.
//! A timed-out hook is killed with its child processes and its output is discarded.

mod failure;
mod process_tree;
mod timeout;
pub mod tool_input;

use failure::HookFailure;
pub(crate) use failure::timeout_detail;
pub(crate) use timeout::effective_timeout;
use oh_my_moda_config::env::subprocess::remove_inherited_credentials;
use oh_my_moda_config::settings::{HookCommand, Settings};
use serde_json::{Value, json};
use std::process::Stdio;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;
use tokio::io::AsyncWriteExt;
use tokio::process::Command;

/// Progress heartbeat interval for long-running hooks in `-p`/SDK sessions (REQ-129).
pub(crate) const HEARTBEAT_INTERVAL: Duration = Duration::from_secs(30);

/// Map ommd tool names to the Claude Code tool names used by hook matchers.
/// Unknown names pass through unchanged.
pub fn claude_tool_name(name: &str) -> String {
    match name {
        "bash" => "Bash".to_string(),
        "read" => "Read".to_string(),
        "write" => "Write".to_string(),
        "edit" => "Edit".to_string(),
        "glob" => "Glob".to_string(),
        "grep" => "Grep".to_string(),
        "webfetch" => "WebFetch".to_string(),
        "memory" => "Memory".to_string(),
        other => other.to_string(),
    }
}

/// Decision returned by a `PreToolUse` hook run.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PreToolUseDecision {
    /// No hook denied the call.
    Allow,
    /// A hook denied the call; the string is the human-readable reason.
    Deny(String),
}

/// Result of running all matching `PreToolUse` hooks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PreToolUseOutcome {
    pub decision: PreToolUseDecision,
    /// One user-facing notice per failed (non-blocking) hook:
    /// `PreToolUse:<Tool> hook failed`, then the failure detail on the next line.
    pub failures: Vec<String>,
    /// The denial comes from a failed hook with `"onFailure": "block"`, so the reason
    /// is already a complete `PreToolUse:<Tool> hook error: ...` message.
    pub denied_by_failure: bool,
}

/// Decision returned by a `Stop` hook run.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StopDecision {
    /// No hook blocked the stop.
    Allow,
    /// A hook blocked the stop; the string is the reason to feed back to the model.
    Block(String),
}

/// Hooks manager.
pub struct Hooks {
    pub(crate) settings: Settings,
    /// `-p`／SDK 非互動模式下，長時間執行的 hook 會每 30 秒發出
    /// 進度心跳（REQ-129）。由 `Hooks::new` 依 `OMMD_NONINTERACTIVE` 判定。
    pub(crate) heartbeat_enabled: bool,
}

#[derive(Debug)]
pub(crate) enum HookOutcome {
    /// Exit code 0.
    Success { stdout: String },
    /// Exit code 2.
    Exit2 { stderr: String },
    /// Any other exit code, or spawn failure.
    Failed { code: Option<i32>, stderr: String },
    /// Killed after reaching its time limit.
    TimedOut(Duration),
}

impl Hooks {
    /// Create a new Hooks instance from the given settings.
    pub fn new(settings: Settings) -> Self {
        oh_my_moda_config::debug::log_with("hooks", || {
            let mut events: Vec<String> = settings
                .hooks
                .hooks
                .iter()
                .map(|(event, groups)| format!("{event}={}", groups.len()))
                .collect();
            events.sort();
            format!("hooks loaded: {} event(s) configured [{}]", events.len(), events.join(", "))
        });
    let heartbeat_enabled =
        oh_my_moda_config::env::lookup_env("OMMD_NONINTERACTIVE").is_some();
    Self { settings, heartbeat_enabled }
}

    /// Run all `PreToolUse` hooks whose matcher matches `tool_name` (mapped
    /// through [`claude_tool_name`]). Exit 2, a JSON deny, or a failure of a hook with
    /// `"onFailure": "block"` blocks; any other hook failure is collected in the
    /// outcome and the remaining hooks still run.
    pub async fn run_pre_tool_use(
        &self,
        tool_name: &str,
        tool_input: &Value,
        session_id: &str,
        cwd: &str,
        scratchpad_dir: Option<&std::path::Path>,
    ) -> PreToolUseOutcome {
        let mapped = claude_tool_name(tool_name);
        let mut context = json!({
            "hook_event_name": "PreToolUse",
            "tool_name": mapped,
            "tool_input": tool_input::to_claude_input(tool_name, tool_input, std::path::Path::new(cwd)),
            "session_id": session_id,
            "cwd": cwd,
        });
        // REQ-197-06(a)：共通欄位加入 `scratchpad_dir`（對齊 CC common input 欄位）。
        if let Some(dir) = scratchpad_dir {
            context["scratchpad_dir"] = json!(dir.to_string_lossy());
        }
        let mut failures = Vec::new();
        for hook in self.matching_hooks("PreToolUse", &mapped) {
            let failure = match self.run_handler("PreToolUse", &hook, &context, self.heartbeat_enabled).await {
                HookOutcome::Success { stdout } => {
                    if let Some(reason) = parse_pre_tool_use_deny(&stdout) {
                        let decision = PreToolUseDecision::Deny(reason);
                        return PreToolUseOutcome { decision, failures, denied_by_failure: false };
                    }
                    invalid_permission_decision(&stdout).map(HookFailure::InvalidOutput)
                }
                HookOutcome::Exit2 { stderr } => {
                    let reason = non_empty(stderr)
                        .unwrap_or_else(|| "denied by PreToolUse hook (exit 2)".to_string());
                    let decision = PreToolUseDecision::Deny(reason);
                    return PreToolUseOutcome { decision, failures, denied_by_failure: false };
                }
                HookOutcome::Failed { code, stderr } => Some(HookFailure::Failed { code, stderr }),
                HookOutcome::TimedOut(limit) => Some(HookFailure::TimedOut(limit)),
            };
            if let Some(failure) = failure {
                if let Some(reason) = failure.block_reason(&mapped, &hook) {
                    oh_my_moda_config::debug::log_with("hooks", || reason.clone());
                    let decision = PreToolUseDecision::Deny(reason);
                    return PreToolUseOutcome { decision, failures, denied_by_failure: true };
                }
                let detail = failure.detail();
                oh_my_moda_config::debug::log_with("hooks", || {
                    format!("PreToolUse:{mapped} hook {:?} failed (non-blocking): {detail}", failure::display_name(&hook))
                });
                failures.push(format!("PreToolUse:{mapped} hook failed\n{detail}"));
            }
        }
        PreToolUseOutcome { decision: PreToolUseDecision::Allow, failures, denied_by_failure: false }
    }

    /// Run all `Stop` hooks. Matcher is not applied to Stop hooks.
    pub async fn run_stop(
        &self,
        session_id: &str,
        cwd: &str,
        scratchpad_dir: Option<&std::path::Path>,
    ) -> StopDecision {
        let mut context = json!({
            "hook_event_name": "Stop",
            "session_id": session_id,
            "cwd": cwd,
        });
        // REQ-197-06(a)：Stop 同樣帶 `scratchpad_dir`（OQ-6 已裁決：Stop 一併帶）。
        if let Some(dir) = scratchpad_dir {
            context["scratchpad_dir"] = json!(dir.to_string_lossy());
        }
        for hook in self.matching_hooks("Stop", "") {
            match self.run_handler("Stop", &hook, &context, self.heartbeat_enabled).await {
                HookOutcome::Success { stdout } => {
                    if let Some(reason) = parse_stop_block(&stdout) {
                        return StopDecision::Block(reason);
                    }
                }
                HookOutcome::Exit2 { stderr } => {
                    let reason = non_empty(stderr)
                        .unwrap_or_else(|| "blocked by Stop hook (exit 2)".to_string());
                    return StopDecision::Block(reason);
                }
                HookOutcome::Failed { code, stderr } => {
                    eprintln!(
                        "warning: Stop hook failed ({}): {}; ignoring",
                        format_hook_failure(code, &stderr),
                        non_empty(stderr).unwrap_or_else(|| "no stderr".to_string())
                    );
                }
                HookOutcome::TimedOut(limit) => {
                    let detail = timeout_detail(limit);
                    eprintln!(
                        "warning: Stop hook failed ({}): {detail}; ignoring",
                        format_hook_failure(None, &detail)
                    );
                }
            }
        }
        StopDecision::Allow
    }

    /// Run one hook with the executor for its type.
    pub(crate) async fn run_handler(
        &self,
        event: &str,
        hook: &HookCommand,
        context: &Value,
        heartbeat_enabled: bool,
    ) -> HookOutcome {
        match hook.kind.as_str() {
            "http" => crate::http::run(event, hook, &self.settings.http_hooks, context, heartbeat_enabled).await,
            _ => run_hook_command(event, hook, context, heartbeat_enabled).await,
        }
    }

    /// Collect the hooks of all groups matching `event`, without repeating identical
    /// HTTP hooks; for `PreToolUse` the group's matcher is applied to `tool_name`.
    pub(crate) fn matching_hooks(&self, event: &str, tool_name: &str) -> Vec<HookCommand> {
        let Some(groups) = self.settings.hooks.hooks.get(event) else {
            return Vec::new();
        };
        let mut out = Vec::new();
        for group in groups {
            if event == "PreToolUse" && !matcher_matches(&group.matcher, tool_name) {
                continue;
            }
            out.extend(group.hooks.iter().cloned());
        }
        let out = crate::http::dedup(out);
        oh_my_moda_config::debug::log_with("hooks", || {
            format!("{event}: {} matching hook command(s) for {tool_name:?}", out.len())
        });
        out
    }
}

fn matcher_matches(matcher: &str, tool_name: &str) -> bool {
    let m = matcher.trim();
    if m.is_empty() || m == "*" {
        return true;
    }
    match regex::Regex::new(m) {
        Ok(re) => re.is_match(tool_name),
        Err(e) => {
            eprintln!("warning: invalid hook matcher regex {m:?}: {e}; skipping hook group");
            false
        }
    }
}

pub(crate) fn non_empty(s: String) -> Option<String> {
    let t = s.trim();
    if t.is_empty() {
        None
    } else {
        Some(t.to_string())
    }
}

pub(crate) fn format_hook_failure(code: Option<i32>, stderr: &str) -> String {
    let detail = non_empty(stderr.to_string()).unwrap_or_else(|| "no stderr output".to_string());
    match code {
        Some(c) => format!("hook failed with exit code {c}: {detail}"),
        None => format!("hook failed: {detail}"),
    }
}

/// Extract the first JSON value from hook stdout: the whole trimmed output if
/// it parses, otherwise the span from the first `{` to the last `}`.
fn parse_stdout_json(stdout: &str) -> Option<Value> {
    let trimmed = stdout.trim();
    if trimmed.is_empty() {
        return None;
    }
    if let Ok(v) = serde_json::from_str::<Value>(trimmed) {
        return Some(v);
    }
    let start = trimmed.find('{')?;
    let end = trimmed.rfind('}')?;
    if end > start {
        serde_json::from_str::<Value>(&trimmed[start..=end]).ok()
    } else {
        None
    }
}

/// `permissionDecision == "deny"` inside `hookSpecificOutput` → reason.
pub(crate) fn parse_pre_tool_use_deny(stdout: &str) -> Option<String> {
    let v = parse_stdout_json(stdout)?;
    let specific = v.get("hookSpecificOutput")?;
    let decision = specific.get("permissionDecision")?.as_str()?;
    if !decision.eq_ignore_ascii_case("deny") {
        return None;
    }
    let reason = specific
        .get("permissionDecisionReason")
        .and_then(Value::as_str)
        .map(str::to_string)
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| "denied by PreToolUse hook".to_string());
    Some(reason)
}

/// A `permissionDecision` outside `allow|deny|ask|defer` → failure detail
/// (FR-145-02: JSON that violates the event schema is a hook failure).
pub(crate) fn invalid_permission_decision(stdout: &str) -> Option<String> {
    let v = parse_stdout_json(stdout)?;
    let decision = v.get("hookSpecificOutput")?.get("permissionDecision")?;
    let valid = decision.as_str().is_some_and(|d| {
        ["allow", "deny", "ask", "defer"].iter().any(|k| d.eq_ignore_ascii_case(k))
    });
    (!valid).then(|| {
        format!("invalid hookSpecificOutput.permissionDecision {decision}: expected one of \"allow\"|\"deny\"|\"ask\"|\"defer\"")
    })
}

/// Top-level `{"decision":"block","reason":"..."}` → reason.
fn parse_stop_block(stdout: &str) -> Option<String> {
    let v = parse_stdout_json(stdout)?;
    if v.get("decision").and_then(Value::as_str) != Some("block") {
        return None;
    }
    let reason = v
        .get("reason")
        .and_then(Value::as_str)
        .map(str::to_string)
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| "blocked by Stop hook".to_string());
    Some(reason)
}

pub(crate) async fn run_hook_command(
    event: &str,
    hook: &HookCommand,
    context: &Value,
    heartbeat_enabled: bool,
) -> HookOutcome {
    if hook.kind != "command" {
        return HookOutcome::Failed {
            code: None,
            stderr: format!(
                "unsupported hook type {:?} (supported: \"command\", \"http\")",
                hook.kind
            ),
        };
    }
    let command = hook.command.trim();
    if command.is_empty() {
        eprintln!("warning: skipping empty hook command");
        return HookOutcome::Success {
            stdout: String::new(),
        };
    }

    let mut cmd = Command::new("sh");
    cmd.arg("-c")
        .arg(command)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    process_tree::isolate(&mut cmd);
    // 移除敏感憑證變數，避免 hook 子行程繼承完整環境並將
    // API 金鑰外洩給模型或任務程式碼。
    remove_inherited_credentials(cmd.as_std_mut());
    let mut child = match cmd.spawn() {
        Ok(c) => c,
        Err(e) => {
            return HookOutcome::Failed {
                code: None,
                stderr: format!("failed to spawn hook {command:?}: {e}"),
            };
        }
    };

    // Feed the context JSON on stdin from a separate task so a hook that
    // never reads stdin cannot deadlock the parent when the payload is large.
    if let Some(mut stdin) = child.stdin.take() {
        let payload = serde_json::to_vec(context).unwrap_or_else(|_| b"{}".to_vec());
        tokio::spawn(async move {
            let _ = stdin.write_all(&payload).await;
            // stdin dropped here, closing the pipe.
        });
    }

    // REQ-129：非互動工作階段（`-p`／SDK）中長時間執行的 hook 每 30 秒
    // 發出一次進度心跳，子程序結束（成功／失敗／逾時）後停止。
    // 心跳為 best-effort：不阻塞 hook，失敗不影響 hook 結果。
    let stop_heartbeat = Arc::new(AtomicBool::new(false));
    if heartbeat_enabled {
        let stop = stop_heartbeat.clone();
        let cmd_name = command.to_string();
        tokio::spawn(async move {
            while !stop.load(Ordering::SeqCst) {
                tokio::time::sleep(HEARTBEAT_INTERVAL).await;
                if stop.load(Ordering::SeqCst) {
                    break;
                }
                send_heartbeat(&cmd_name);
            }
        });
    }

    let limit = timeout::effective_timeout(event, hook);
    let result = match process_tree::wait_output(child, limit).await {
        Ok(Ok(output)) => {
            let stdout = String::from_utf8_lossy(&output.stdout).into_owned();
            let stderr = String::from_utf8_lossy(&output.stderr).into_owned();
            oh_my_moda_config::debug::log_with("hooks", || {
                format!("hook command {command:?} exited with {:?}", output.status.code())
            });
            match output.status.code() {
                Some(0) => HookOutcome::Success { stdout },
                Some(2) => HookOutcome::Exit2 { stderr },
                code => HookOutcome::Failed { code, stderr },
            }
        }
        Ok(Err(e)) => HookOutcome::Failed {
            code: None,
            stderr: format!("failed to wait on hook {command:?}: {e}"),
        },
        Err(_) => HookOutcome::TimedOut(limit),
    };
    stop_heartbeat.store(true, Ordering::SeqCst);
    result
}

/// REQ-129：發出一次進度心跳（僅含「仍在進行」與 hook 識別，不含
/// hook stdout/stderr）。除錯輸出未啟用或寫入失敗時靜默不做（best-effort）。
pub(crate) fn send_heartbeat(command: &str) {
    oh_my_moda_config::debug::log_with("hooks", || {
        format!("hook progress: still running {command:?}")
    });
}

#[cfg(test)]
mod tests;
