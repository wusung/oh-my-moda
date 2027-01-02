//! Claude Code-compatible hook execution.
//!
//! Supported events: `PreToolUse`, `PostToolUse`, `PostToolUseFailure`, `Stop` and `Interrupt`.
//!
//! # Matcher semantics
//! Same as Claude Code, see `hook/matcher.rs`: a list of full names (`Write|Edit`), or an
//! unanchored regular expression when it has any other character (`^Web`). The tool events compare
//! the (Claude Code mapped) tool name and `Interrupt` the `source`; `Stop` hooks always run.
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
//!   see `hook/failure.rs` (SA-311). `Stop` and `Interrupt` ignore `onFailure`;
//! - `additionalContext` is returned for the model whatever the decision (D-202).
//!
//! # PostToolUse and PostToolUseFailure
//! Run after a tool was executed, see `hook/post_tool.rs` (SA-346). They cannot undo the call:
//! `additionalContext`, `block`, exit 2 and a failure with `"onFailure": "block"` send text to the
//! model, and `{"continue":false}` from `PostToolUse` ends the turn. `updatedToolOutput` replaces the result
//! the model sees, see `hook/post_tool/rewrite.rs`. Matching hooks run in parallel.
//!
//! # Stop
//! Every hook runs before the answers are merged, see `hook/stop.rs` (D-202):
//! - `{"continue":false}` ends the turn, whatever the other hooks answer;
//! - `{"decision":"block"}`, exit 2 or `additionalContext` continue the conversation
//!   (the caller enforces the cap);
//! - any other non-zero exit without a valid decision → a warning is printed to
//!   stderr and the stop is allowed.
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
mod matcher;
mod merge;
mod missing_script;
mod permission_denied;
mod permission_request;
mod plugin;
pub mod post_tool;
pub mod post_tool_batch;
mod pre_compact;
mod process_tree;
mod session_end;
mod session_start;
mod spawn;
mod stop;
mod stop_failure;
mod subagent_start;
mod timeout;
pub mod tool_input;
mod user_prompt;
mod user_prompt_expansion;

pub use decision::{HookSource, PreToolUseDecision};
pub use permission_denied::{PermissionDeniedInput, PermissionDeniedOutcome};
pub use permission_request::{PermissionAnswer, PermissionRequestInput, PermissionRequestOutcome};
pub use plugin::{create_data_dir, PluginHooks};
pub use post_tool::{FinishedTool, OutputRewrite, PostToolOutcome, PostToolSession};
pub use post_tool_batch::{FinishedToolCall, PostToolBatchInput, PostToolBatchOutcome};
pub use pre_compact::{PreCompactInput, PreCompactOutcome};
#[cfg(unix)]
pub use process_tree::live::kill_live_trees;
pub use session_end::SessionEndInput;
pub use session_start::{SessionStartInput, SessionStartOutcome};
pub use stop::{StopInput, StopOutcome};
pub use stop_failure::StopFailureInput;
pub use subagent_start::{SubagentStartInput, SubagentStartOutcome};
pub use user_prompt::{PromptContext, UserPromptInput, UserPromptOutcome};
pub use user_prompt_expansion::UserPromptExpansionInput;
pub(crate) use decision::{invalid_permission_decision, parse_pre_tool_use_deny};
pub(crate) use failure::timeout_detail;
pub(crate) use timeout::effective_timeout;
use oh_my_moda_config::printable::printable;
use oh_my_moda_config::settings::hook_policy::HookScope;
use oh_my_moda_config::settings::{HookCommand, HookMatcher, Settings};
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

/// 隨 hook 輸入送出的路徑與代理；沒有的欄位省略。
#[derive(Debug, Clone, Copy, Default)]
pub struct HookPaths<'a> {
    pub scratchpad_dir: Option<&'a std::path::Path>,
    /// 會話檔；不保存會話時沒有。
    pub transcript_path: Option<&'a std::path::Path>,
    /// 執行中的子代理（id、類型）；主會話沒有（SA-392）。
    pub agent: Option<(&'a str, &'a str)>,
}

impl HookPaths<'_> {
    pub(crate) fn add_to(self, context: &mut Value) {
        for (key, path) in [("scratchpad_dir", self.scratchpad_dir), ("transcript_path", self.transcript_path)] {
            if let Some(path) = path {
                context[key] = json!(path.to_string_lossy());
            }
        }
        if let Some((id, kind)) = self.agent {
            context["agent_id"] = json!(id);
            context["agent_type"] = json!(kind);
        }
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
    /// `additionalContext` of every hook in configuration order, whatever the decision
    /// (D-202, REQ-004 FR-004-14).
    pub contexts: Vec<String>,
    /// `{"continue": false}`：結束回合的理由；沒有 `stopReason` 時用預設值（SA-346 批次 1c）。
    pub stop: Option<String>,
    /// 頂層 `systemMessage` 的內容；每個 hook 各顯示一則，依設定順序（SA-346 批次 1c）。
    pub system_messages: Vec<String>,
}

/// Hooks manager.
#[derive(Clone)]
pub struct Hooks {
    pub(crate) settings: Settings,
    /// `-p`／SDK 非互動模式下，長時間執行的 hook 會每 30 秒發出
    /// 進度心跳（REQ-129）。由 `Hooks::new` 依 `OMMD_NONINTERACTIVE` 判定。
    pub(crate) heartbeat_enabled: bool,
    /// 已載入的外掛 hook，依載入順序；只在 `HookScope::All` 時執行（FR-311-19）。
    pub(crate) plugins: Vec<PluginHooks>,
    /// 目前代理定義的 hook 群組，依來源順序；只在 `HookScope::All` 時執行（SA-392）。
    pub(crate) agent: Vec<(String, HookMatcher)>,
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
        Self { settings, heartbeat_enabled, plugins: Vec::new(), agent: Vec::new() }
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

    /// 設定目前代理定義的 hook 群組（SA-392）。
    pub fn set_agent(&mut self, agent: Vec<(String, HookMatcher)>) {
        self.agent = agent;
    }

    /// 帶回自身，並設定目前代理定義的 hook 群組（SA-392）。
    #[must_use]
    pub fn with_agent(mut self, agent: Vec<(String, HookMatcher)>) -> Self {
        self.agent = agent;
        self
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
        paths: HookPaths<'_>,
    ) -> PreToolUseOutcome {
        let mapped = claude_tool_name(tool_name);
        let mut context = json!({
            "hook_event_name": "PreToolUse",
            "tool_name": mapped,
            "tool_input": tool_input::to_claude_input(tool_name, tool_input, std::path::Path::new(cwd)),
            "session_id": session_id,
            "cwd": cwd,
        });
        paths.add_to(&mut context);
        let (mut verdicts, mut failures, mut warnings, mut contexts) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
        for matched in self.matching_hooks("PreToolUse", &mapped) {
            let outcome = self.run_handler("PreToolUse", &matched, &context, self.heartbeat_enabled).await;
            let mut verdict = decision::judge(&mapped, &matched.hook, outcome, matched.plugin_name());
            if matched.hook.condition.is_some() {
                verdict.withhold_approval();
            }
            verdict.source = matched.plugin_name().map_or(HookSource::Settings, |n| HookSource::Plugin(printable(n)));
            oh_my_moda_config::debug::log_with("hooks", || {
                let name = failure::display_name(&matched.hook);
                format!("PreToolUse:{mapped} hook {name:?}: {:?}, failure: {:?}", verdict.decision, verdict.failure)
            });
            failures.extend(verdict.failure.iter().map(|detail| format!("PreToolUse:{mapped} hook failed\n{detail}")));
            warnings.extend(verdict.loose.iter().filter_map(|p| decision::loose_warning(session_id, &matched.hook, p)));
            contexts.extend(verdict.context.take());
            verdicts.push(verdict);
        }
        let merge::Merged { decision, updated_input, source, by_failure, end, stop_reason, system_messages } = merge::merge(verdicts);
        let stop = if end {
            stop_reason.or_else(|| Some("Execution stopped by PreToolUse hook".to_string()))
        } else {
            None
        };
        PreToolUseOutcome { decision, source, updated_input, warnings, failures, denied_by_failure: by_failure, contexts, stop, system_messages }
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

    /// 設定檔、代理或外掛有沒有設定這個事件；不看 matcher 與政策，只用來略過不必要的準備。
    pub(crate) fn configured(&self, event: &str) -> bool {
        let has = |groups: &[(String, HookMatcher)]| groups.iter().any(|(name, _)| name == event);
        self.settings.hooks.hooks.contains_key(event) || has(&self.agent) || self.plugins.iter().any(|p| has(&p.groups))
    }

    /// Collect the hooks matching `event`: 設定檔在前（同層去重），外掛依載入順序在後（只在同一外掛內去重，
    /// 設定檔與外掛、外掛與外掛之間不去重）。`target` 是 matcher 比對的對象，見 [`matcher::applies`]。
    /// 外掛 hook 只在 [`HookScope::All`] 時執行（FR-311-19）。
    pub(crate) fn matching_hooks(&self, event: &str, target: &str) -> Vec<Matched> {
        let mut out: Vec<Matched> = Vec::new();
        if let Some(groups) = self.settings.hooks.hooks.get(event) {
            let mut hooks = Vec::new();
            for group in groups {
                if !matcher::applies(event, &group.matcher, target) {
                    continue;
                }
                hooks.extend(group.hooks.iter().cloned());
            }
            out.extend(dedup(hooks).into_iter().map(|hook| Matched { hook, plugin: None }));
        }
        if self.settings.hook_policy.scope() == HookScope::All {
            // 代理自己的 hook：代理內去重，與設定檔／外掛不去重；`Matched.plugin` 為 `None`。
            let mut hooks = Vec::new();
            for (group_event, group) in &self.agent {
                // 代理定義的 `Stop` 在子代理結束時以 `SubagentStop` 執行；matcher 依寫下的事件判斷，`Stop` 不看 matcher。
                let same = group_event == event || (event == "SubagentStop" && group_event == "Stop");
                if !same || !matcher::applies(group_event, &group.matcher, target) {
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
                    if group_event != event || !matcher::applies(event, &group.matcher, target) {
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
            oh_my_moda_config::terminal_output::print(|| eprintln!("warning: skipping empty hook command"));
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
