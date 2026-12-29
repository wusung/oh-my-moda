//! Claude Code-compatible hook execution.
//!
//! Supported events: `PreToolUse`, `Stop` and `Interrupt`.
//!
//! # Matcher semantics
//! A hook group's `matcher` is a regular expression applied with **search**
//! semantics to the (Claude Code mapped) tool name — `Write|Edit` matches
//! `Edit`, `*` or a missing matcher matches everything. An invalid regex is
//! reported on stderr and the group matches nothing. For `Interrupt` the matcher is
//! compared with `source`, see `interrupt.rs`; `Stop` hooks always run.
//!
//! # PreToolUse
//! The hook receives this JSON on stdin:
//! `{"hook_event_name":"PreToolUse","tool_name":...,"tool_input":{...},"session_id":"...","cwd":"..."}`
//! (`tool_input` uses Claude Code's field names, see `hook/tool_input.rs`).
//!
//! Every matching hook runs with the model's original input; the decisions are then merged
//! (D-196, REQ-004 FR-004-08～10). Parsing is in `hook/decision.rs`, merging in `hook/merge.rs`:
//! - `hookSpecificOutput.permissionDecision` (`allow|deny|ask|defer`) or the top-level
//!   `decision` (`approve|block`), optionally with `updatedInput`;
//! - exit 2 → deny, stderr is the reason, stdout is ignored;
//! - any other non-zero exit → a valid decision still counts, otherwise it is a failure;
//! - failure (non-zero exit, spawn failure, timeout, or JSON outside the schema) → non-blocking
//!   like Claude Code (D-075, REQ-145 FR-145-02): returned in [`PreToolUseOutcome::failures`]
//!   for the caller to display. It is never sent to the model, and nothing is printed here.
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
//! # `args`
//! With `args` the `command` is executed directly, without a shell, see `hook/spawn.rs`.
//!
//! # Timeout
//! Each hook's `timeout` (seconds) overrides the event/type default, see `hook/timeout.rs`.
//! A timed-out hook is killed with its child processes and its output is discarded.

mod decision;
mod failure;
mod merge;
mod missing_script;
mod plugin;
mod process_tree;
mod spawn;
mod timeout;
pub mod tool_input;

use decision::parse_stdout_json;
pub use decision::{HookSource, PreToolUseDecision};
pub use plugin::PluginHooks;
pub(crate) use decision::{invalid_permission_decision, parse_pre_tool_use_deny};
pub(crate) use failure::timeout_detail;
pub(crate) use timeout::effective_timeout;
use oh_my_moda_config::printable::printable;
use oh_my_moda_config::settings::hook_policy::HookScope;
use oh_my_moda_config::settings::{HookCommand, Settings};
use serde_json::{Value, json};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;
use tokio::io::AsyncWriteExt;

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

/// Result of running all matching `PreToolUse` hooks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PreToolUseOutcome {
    /// Merged decision; its reason and `source` come from the same hook.
    pub decision: PreToolUseDecision,
    pub source: HookSource,
    /// Replacement for the whole tool input, in Claude Code's field names.
    pub updated_input: Option<Value>,
    /// Lines for stderr: denies that Claude Code would not accept, once per hook and session.
    pub warnings: Vec<String>,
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
    /// 已載入的外掛 hook，依載入順序；只在 `HookScope::All` 時執行（FR-311-19）。
    pub(crate) plugins: Vec<PluginHooks>,
}

/// 一筆待執行的 hook 與來源：設定檔為 `plugin: None`，外掛為該外掛。
#[derive(Clone)]
pub(crate) struct Matched {
    pub hook: HookCommand,
    pub plugin: Option<PluginHooks>,
}

impl Matched {
    /// 來源外掛的名稱（設定檔為 `None`）。
    pub(crate) fn plugin_name(&self) -> Option<&str> {
        self.plugin.as_ref().map(|p| p.name.as_str())
    }
}

#[derive(Debug)]
pub(crate) enum HookOutcome {
    /// Exit code 0.
    Success { stdout: String },
    /// Exit code 2.
    Exit2 { stdout: String, stderr: String },
    /// Any other exit code; `None` when killed by a signal.
    Exited { code: Option<i32>, stdout: String, stderr: String },
    /// Spawn failure, or a failed HTTP hook.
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
        let heartbeat_enabled = oh_my_moda_config::env::lookup_env("OMMD_NONINTERACTIVE").is_some();
        Self { settings, heartbeat_enabled, plugins: Vec::new() }
    }

    /// 加入已載入外掛的 hook（依載入順序排在設定檔之後）。
    #[must_use]
    pub fn with_plugins(mut self, plugins: Vec<PluginHooks>) -> Self {
        self.plugins = plugins;
        self
    }

    /// 取代已載入的外掛 hook（`AgenticLoop` 每次執行前同步）。
    pub fn set_plugins(&mut self, plugins: Vec<PluginHooks>) {
        self.plugins = plugins;
    }

    /// Run all `PreToolUse` hooks whose matcher matches `tool_name` (mapped
    /// through [`claude_tool_name`]) and merge their decisions. No hook is skipped, not
    /// even after a deny.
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
        let (mut verdicts, mut failures, mut warnings) = (Vec::new(), Vec::new(), Vec::new());
        for matched in self.matching_hooks("PreToolUse", &mapped) {
            let outcome = self.run_handler("PreToolUse", &matched, &context, self.heartbeat_enabled).await;
            let mut verdict = decision::judge(&mapped, &matched.hook, outcome, matched.plugin_name());
            verdict.source = matched.plugin_name().map_or(HookSource::Settings, |n| HookSource::Plugin(printable(n)));
            oh_my_moda_config::debug::log_with("hooks", || {
                let name = failure::display_name(&matched.hook);
                format!("PreToolUse:{mapped} hook {name:?}: {:?}, failure: {:?}", verdict.decision, verdict.failure)
            });
            failures.extend(verdict.failure.iter().map(|detail| format!("PreToolUse:{mapped} hook failed\n{detail}")));
            warnings.extend(verdict.loose.iter().filter_map(|p| decision::loose_warning(session_id, &matched.hook, p)));
            verdicts.push(verdict);
        }
        let merge::Merged { decision, updated_input, source, by_failure } = merge::merge(verdicts);
        PreToolUseOutcome { decision, source, updated_input, warnings, failures, denied_by_failure: by_failure }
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
        for matched in self.matching_hooks("Stop", "") {
            match self.run_handler("Stop", &matched, &context, self.heartbeat_enabled).await {
                HookOutcome::Success { stdout } => {
                    if let Some(reason) = parse_stop_block(&stdout) {
                        return StopDecision::Block(reason);
                    }
                }
                HookOutcome::Exit2 { stdout, stderr } => {
                    if missing_script::is_missing_script("Stop", matched.plugin.is_some(), &stdout, &stderr)
                    {
                        eprintln!(
                            "warning: Stop hook failed ({}): {}; ignoring",
                            format_hook_failure(Some(2), &stderr),
                            non_empty(stderr.clone()).unwrap_or_else(|| "no stderr".to_string())
                        );
                        continue;
                    }
                    let reason = non_empty(stderr)
                        .unwrap_or_else(|| "blocked by Stop hook (exit 2)".to_string());
                    return StopDecision::Block(reason);
                }
                HookOutcome::Failed { code, stderr } | HookOutcome::Exited { code, stderr, .. } => {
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
        matched: &Matched,
        context: &Value,
        heartbeat_enabled: bool,
    ) -> HookOutcome {
        let hook = &matched.hook;
        match hook.kind.as_str() {
            "http" => crate::http::run(event, hook, &self.settings.http_hooks, context, heartbeat_enabled).await,
            _ => run_hook_command(event, hook, context, heartbeat_enabled, matched.plugin.as_ref()).await,
        }
    }

    /// Collect the hooks matching `event`: 設定檔在前（同層去重），外掛依載入順序在後（只在同一外掛內去重，
    /// 設定檔與外掛、外掛與外掛之間不去重）。`target` 是 matcher 比對的對象，見 [`group_applies`]。
    /// 外掛 hook 只在 [`HookScope::All`] 時執行（FR-311-19）。
    pub(crate) fn matching_hooks(&self, event: &str, target: &str) -> Vec<Matched> {
        let mut out: Vec<Matched> = Vec::new();
        if let Some(groups) = self.settings.hooks.hooks.get(event) {
            let mut hooks = Vec::new();
            for group in groups {
                if !group_applies(event, &group.matcher, target) {
                    continue;
                }
                hooks.extend(group.hooks.iter().cloned());
            }
            out.extend(dedup(hooks).into_iter().map(|hook| Matched { hook, plugin: None }));
        }
        if self.settings.hook_policy.scope() == HookScope::All {
            for plugin in &self.plugins {
                // 同一外掛內跨 matcher 去重（`Bash` 與 `*` 寫同一個 hook 只執行一次）；外掛之間不去重。
                let mut hooks = Vec::new();
                for (group_event, group) in &plugin.groups {
                    if group_event != event || !group_applies(event, &group.matcher, target) {
                        continue;
                    }
                    hooks.extend(group.hooks.iter().cloned());
                }
                out.extend(dedup(hooks).into_iter().map(|hook| Matched { hook, plugin: Some(plugin.clone()) }));
            }
        }
        oh_my_moda_config::debug::log_with("hooks", || {
            format!("{event}: {} matching hook command(s) for {target:?}", out.len())
        });
        out
    }
}

/// 同一事件中欄位完全相同的 hook 只留第一個，不論來自哪一層或哪個 matcher
/// （同 Claude Code；REQ-305 FR-305-12、D-177）。
fn dedup(hooks: Vec<HookCommand>) -> Vec<HookCommand> {
    let mut out: Vec<HookCommand> = Vec::with_capacity(hooks.len());
    for hook in hooks {
        if !out.contains(&hook) {
            out.push(hook);
        }
    }
    out
}

/// 一組 hook 的 matcher 是否符合：`PreToolUse` 比對工具名稱，`Interrupt` 比對中斷來源，其他事件不套用 matcher。
fn group_applies(event: &str, matcher: &str, target: &str) -> bool {
    match event {
        "PreToolUse" => matcher_matches(matcher, target),
        "Interrupt" => crate::interrupt::source_matches(matcher, target),
        _ => true,
    }
}

pub(crate) fn matcher_matches(matcher: &str, tool_name: &str) -> bool {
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
    plugin: Option<&PluginHooks>,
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
    if let Some(plugin) = plugin {
        if let Err(stderr) = plugin::precheck(hook, plugin) {
            return HookOutcome::Failed { code: None, stderr };
        }
    }
    let command = hook.command.trim();
    let mut cmd = match spawn::command(hook, context, plugin) {
        Ok(Some(cmd)) => cmd,
        Ok(None) => {
            eprintln!("warning: skipping empty hook command");
            return HookOutcome::Success { stdout: String::new() };
        }
        Err(stderr) => return HookOutcome::Failed { code: None, stderr },
    };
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
                Some(2) => HookOutcome::Exit2 { stdout, stderr },
                code => HookOutcome::Exited { code, stdout, stderr },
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
#[cfg(test)]
mod plugin_tests;
