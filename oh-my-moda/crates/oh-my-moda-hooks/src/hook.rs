//! Claude Code-compatible hook execution.
//!
//! Supported events: `PreToolUse` and `Stop`.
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
//!
//! Decision protocol (per hook command, in settings order):
//! - exit 0, stdout without a JSON decision → allow (next hook runs);
//! - exit 0, stdout containing
//!   `{"hookSpecificOutput":{"hookEventName":"PreToolUse","permissionDecision":"deny","permissionDecisionReason":"..."}}`
//!   → deny, the reason is used as the tool_result for the tool_use;
//! - exit 2 → deny, stderr is the reason;
//! - any other non-zero exit, spawn failure or 30s timeout → deny (fail-closed), stderr is the reason.
//!
//! # Stop
//! The hook receives `{"hook_event_name":"Stop","session_id":"...","cwd":"..."}`.
//! - exit 2, or stdout with `{"decision":"block","reason":"..."}` → block;
//!   `reason` is fed back to the model as a user message (caller enforces the
//!   retry cap).
//! - any other non-zero exit → a warning is printed to stderr and the stop is allowed.
//! - exit 0 without a block decision → allow.

use oh_my_moda_config::settings::{HookCommand, Settings};
use serde_json::{Value, json};
use std::process::Stdio;
use std::time::Duration;
use tokio::io::AsyncWriteExt;
use tokio::process::Command;

/// Fixed hook timeout (handoff scope: no configurable timeout in this iteration).
const HOOK_TIMEOUT: Duration = Duration::from_secs(30);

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
    settings: Settings,
}

enum HookOutcome {
    /// Exit code 0.
    Success { stdout: String },
    /// Exit code 2.
    Exit2 { stderr: String },
    /// Any other exit code, spawn failure, or timeout.
    Failed { code: Option<i32>, stderr: String },
}

impl Hooks {
    /// Create a new Hooks instance from the given settings.
    pub fn new(settings: Settings) -> Self {
        Self { settings }
    }

    /// Run all `PreToolUse` hooks whose matcher matches `tool_name` (mapped
    /// through [`claude_tool_name`]). Fail-closed: any hook failure denies.
    pub async fn run_pre_tool_use(
        &self,
        tool_name: &str,
        tool_input: &Value,
        session_id: &str,
        cwd: &str,
    ) -> PreToolUseDecision {
        let mapped = claude_tool_name(tool_name);
        let context = json!({
            "hook_event_name": "PreToolUse",
            "tool_name": mapped,
            "tool_input": tool_input,
            "session_id": session_id,
            "cwd": cwd,
        });
        for hook in self.matching_hooks("PreToolUse", &mapped) {
            match run_hook_command(&hook, &context).await {
                HookOutcome::Success { stdout } => {
                    if let Some(reason) = parse_pre_tool_use_deny(&stdout) {
                        return PreToolUseDecision::Deny(reason);
                    }
                }
                HookOutcome::Exit2 { stderr } => {
                    let reason = non_empty(stderr)
                        .unwrap_or_else(|| "denied by PreToolUse hook (exit 2)".to_string());
                    return PreToolUseDecision::Deny(reason);
                }
                HookOutcome::Failed { code, stderr } => {
                    let reason = format_hook_failure(code, &stderr);
                    return PreToolUseDecision::Deny(reason);
                }
            }
        }
        PreToolUseDecision::Allow
    }

    /// Run all `Stop` hooks. Matcher is not applied to Stop hooks.
    pub async fn run_stop(&self, session_id: &str, cwd: &str) -> StopDecision {
        let context = json!({
            "hook_event_name": "Stop",
            "session_id": session_id,
            "cwd": cwd,
        });
        for hook in self.matching_hooks("Stop", "") {
            match run_hook_command(&hook, &context).await {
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
            }
        }
        StopDecision::Allow
    }

    /// Collect the hook commands of all groups matching `event`; for
    /// `PreToolUse` the group's matcher is applied to `tool_name`.
    fn matching_hooks(&self, event: &str, tool_name: &str) -> Vec<HookCommand> {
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

fn non_empty(s: String) -> Option<String> {
    let t = s.trim();
    if t.is_empty() {
        None
    } else {
        Some(t.to_string())
    }
}

fn format_hook_failure(code: Option<i32>, stderr: &str) -> String {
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
fn parse_pre_tool_use_deny(stdout: &str) -> Option<String> {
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

async fn run_hook_command(hook: &HookCommand, context: &Value) -> HookOutcome {
    if hook.kind != "command" {
        return HookOutcome::Failed {
            code: None,
            stderr: format!(
                "unsupported hook type {:?} (only \"command\" is supported)",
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

    let mut child = match Command::new("sh")
        .arg("-c")
        .arg(command)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(true)
        .spawn()
    {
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

    match tokio::time::timeout(HOOK_TIMEOUT, child.wait_with_output()).await {
        Ok(Ok(output)) => {
            let stdout = String::from_utf8_lossy(&output.stdout).into_owned();
            let stderr = String::from_utf8_lossy(&output.stderr).into_owned();
            match output.status.code() {
                Some(0) => HookOutcome::Success { stdout },
                Some(2) => HookOutcome::Exit2 { stderr },
                other => HookOutcome::Failed {
                    code: other,
                    stderr,
                },
            }
        }
        Ok(Err(e)) => HookOutcome::Failed {
            code: None,
            stderr: format!("failed to wait on hook {command:?}: {e}"),
        },
        Err(_) => HookOutcome::Failed {
            code: None,
            stderr: format!("hook timed out after {}s", HOOK_TIMEOUT.as_secs()),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use std::sync::atomic::{AtomicU64, Ordering};

    static COUNTER: AtomicU64 = AtomicU64::new(0);

    fn temp_path(tag: &str) -> std::path::PathBuf {
        let n = COUNTER.fetch_add(1, Ordering::SeqCst);
        std::env::temp_dir().join(format!(
            "ommd-hook-test-{}-{}-{}",
            tag,
            std::process::id(),
            n
        ))
    }

    fn settings_with_hooks(event: &str, matcher: &str, command: &str) -> Settings {
        let mut settings = Settings::default();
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

    #[test]
    fn claude_tool_name_maps_known_tools() {
        assert_eq!(claude_tool_name("bash"), "Bash");
        assert_eq!(claude_tool_name("read"), "Read");
        assert_eq!(claude_tool_name("write"), "Write");
        assert_eq!(claude_tool_name("edit"), "Edit");
        assert_eq!(claude_tool_name("glob"), "Glob");
        assert_eq!(claude_tool_name("grep"), "Grep");
        assert_eq!(claude_tool_name("webfetch"), "WebFetch");
        assert_eq!(claude_tool_name("Agent"), "Agent");
        assert_eq!(claude_tool_name("create_subagent"), "create_subagent");
    }

    #[test]
    fn matcher_regex_search_semantics() {
        assert!(matcher_matches("Write|Edit", "Edit"));
        assert!(matcher_matches("Write|Edit", "Write"));
        assert!(!matcher_matches("Write|Edit", "Bash"));
        assert!(matcher_matches("*", "Bash"));
        assert!(matcher_matches("", "Bash"));
        assert!(matcher_matches("Bash", "Bash"));
        assert!(matcher_matches("Bash", "BashExtra")); // search semantics, not full match
        assert!(!matcher_matches("^Bash$", "BashExtra"));
        assert!(!matcher_matches("[invalid", "Bash")); // invalid regex matches nothing
    }

    #[tokio::test]
    async fn pre_tool_use_allows_when_hook_exits_zero_silently() {
        let settings = settings_with_hooks("PreToolUse", "Bash", "exit 0");
        let hooks = Hooks::new(settings);
        let decision = hooks
            .run_pre_tool_use("bash", &json!({"command": "echo hi"}), "sess", "/tmp")
            .await;
        assert_eq!(decision, PreToolUseDecision::Allow);
    }

    #[tokio::test]
    async fn pre_tool_use_denies_on_exit_2_with_stderr_reason() {
        let settings = settings_with_hooks("PreToolUse", "Bash", "echo '已攔截' >&2; exit 2");
        let hooks = Hooks::new(settings);
        let decision = hooks
            .run_pre_tool_use("bash", &json!({"command": "git stash"}), "sess", "/tmp")
            .await;
        assert_eq!(decision, PreToolUseDecision::Deny("已攔截".to_string()));
    }

    #[tokio::test]
    async fn pre_tool_use_denies_on_other_nonzero_exit() {
        let settings = settings_with_hooks("PreToolUse", "Bash", "echo 'boom' >&2; exit 1");
        let hooks = Hooks::new(settings);
        let decision = hooks
            .run_pre_tool_use("bash", &json!({}), "sess", "/tmp")
            .await;
        match decision {
            PreToolUseDecision::Deny(reason) => assert!(reason.contains("boom")),
            other => panic!("expected Deny, got {other:?}"),
        }
    }

    #[tokio::test]
    async fn pre_tool_use_denies_on_stdout_deny_json() {
        let script = r#"echo '{"hookSpecificOutput":{"hookEventName":"PreToolUse","permissionDecision":"deny","permissionDecisionReason":"nope"}}'; exit 0"#;
        let settings = settings_with_hooks("PreToolUse", "Bash", script);
        let hooks = Hooks::new(settings);
        let decision = hooks
            .run_pre_tool_use("bash", &json!({}), "sess", "/tmp")
            .await;
        assert_eq!(decision, PreToolUseDecision::Deny("nope".to_string()));
    }

    #[tokio::test]
    async fn pre_tool_use_matcher_selects_tools() {
        // Marker file must NOT be created when the matcher does not match.
        let marker = temp_path("matcher-marker");
        let marker_s = marker.to_str().unwrap().to_string();
        let script = format!("touch {marker_s}; exit 2");
        let settings = settings_with_hooks("PreToolUse", "Write|Edit", &script);
        let hooks = Hooks::new(settings);
        let decision = hooks
            .run_pre_tool_use("bash", &json!({"command": "echo hi"}), "sess", "/tmp")
            .await;
        assert_eq!(decision, PreToolUseDecision::Allow);
        assert!(!marker.exists(), "hook must not run for non-matching tool");

        // ... and must run for a matching tool.
        let decision = hooks
            .run_pre_tool_use("edit", &json!({}), "sess", "/tmp")
            .await;
        assert!(matches!(decision, PreToolUseDecision::Deny(_)));
        assert!(marker.exists(), "hook must run for matching tool");
        let _ = std::fs::remove_file(&marker);
    }

    #[tokio::test]
    async fn pre_tool_use_receives_context_json_on_stdin() {
        let captured = temp_path("stdin-capture");
        let captured_s = captured.to_str().unwrap().to_string();
        let settings =
            settings_with_hooks("PreToolUse", "Bash", &format!("cat > {captured_s}; exit 0"));
        let hooks = Hooks::new(settings);
        let decision = hooks
            .run_pre_tool_use(
                "bash",
                &json!({"command": "echo hi"}),
                "session-123",
                "/some/cwd",
            )
            .await;
        assert_eq!(decision, PreToolUseDecision::Allow);
        let payload: Value =
            serde_json::from_str(&std::fs::read_to_string(&captured).unwrap()).unwrap();
        assert_eq!(payload["hook_event_name"], "PreToolUse");
        assert_eq!(payload["tool_name"], "Bash");
        assert_eq!(payload["tool_input"]["command"], "echo hi");
        assert_eq!(payload["session_id"], "session-123");
        assert_eq!(payload["cwd"], "/some/cwd");
        let _ = std::fs::remove_file(&captured);
    }

    #[tokio::test]
    async fn stop_hook_blocks_on_exit_2() {
        let settings = settings_with_hooks("Stop", "*", "echo 'not done yet' >&2; exit 2");
        let hooks = Hooks::new(settings);
        let decision = hooks.run_stop("sess", "/tmp").await;
        assert_eq!(decision, StopDecision::Block("not done yet".to_string()));
    }

    #[tokio::test]
    async fn stop_hook_blocks_on_stdout_decision_block() {
        let settings = settings_with_hooks(
            "Stop",
            "*",
            r#"echo '{"decision":"block","reason":"keep going"}'"#,
        );
        let hooks = Hooks::new(settings);
        let decision = hooks.run_stop("sess", "/tmp").await;
        assert_eq!(decision, StopDecision::Block("keep going".to_string()));
    }

    #[tokio::test]
    async fn stop_hook_allows_on_exit_0_without_decision() {
        let settings = settings_with_hooks("Stop", "*", "exit 0");
        let hooks = Hooks::new(settings);
        let decision = hooks.run_stop("sess", "/tmp").await;
        assert_eq!(decision, StopDecision::Allow);
    }

    #[tokio::test]
    async fn stop_hook_allows_with_warning_on_other_nonzero_exit() {
        let settings = settings_with_hooks("Stop", "*", "echo 'boom' >&2; exit 1");
        let hooks = Hooks::new(settings);
        let decision = hooks.run_stop("sess", "/tmp").await;
        assert_eq!(decision, StopDecision::Allow);
    }

    #[tokio::test]
    async fn unsupported_hook_type_fails_closed_for_pre_tool_use() {
        let mut settings = Settings::default();
        settings.hooks.hooks.insert(
            "PreToolUse".to_string(),
            vec![oh_my_moda_config::settings::HookMatcher {
                matcher: "*".to_string(),
                hooks: vec![oh_my_moda_config::settings::HookCommand {
                    kind: "python".to_string(),
                    command: "whatever".to_string(),
                }],
            }],
        );
        let hooks = Hooks::new(settings);
        let decision = hooks
            .run_pre_tool_use("bash", &json!({}), "sess", "/tmp")
            .await;
        assert!(matches!(decision, PreToolUseDecision::Deny(_)));
    }
}
