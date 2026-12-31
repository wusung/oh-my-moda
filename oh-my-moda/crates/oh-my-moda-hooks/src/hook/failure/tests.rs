use crate::hook::{HookPaths, Hooks, PreToolUseDecision, PreToolUseOutcome, StopInput, StopOutcome};
use oh_my_moda_config::settings::{HookCommand, HookMatcher, HookOnFailure, HookTimeout, Settings};
use serde_json::json;
use std::time::Duration;

fn hook(command: &str, on_failure: HookOnFailure) -> HookCommand {
    HookCommand { command: command.to_string(), on_failure, ..Default::default() }
}

fn hooks(event: &str, hooks: Vec<HookCommand>) -> Hooks {
    let mut settings = Settings::default();
    settings.hooks.hooks.insert(event.to_string(), vec![HookMatcher { hooks, ..Default::default() }]);
    Hooks::new(settings)
}

async fn run(list: Vec<HookCommand>) -> PreToolUseOutcome {
    hooks("PreToolUse", list).run_pre_tool_use("bash", &json!({}), "sess", "/tmp", HookPaths::default()).await
}

fn reason(outcome: &PreToolUseOutcome) -> &str {
    assert!(outcome.denied_by_failure);
    match &outcome.decision {
        PreToolUseDecision::Deny(reason) => reason,
        _ => panic!("應阻擋"),
    }
}

fn first_line(command: &str, what: &str) -> String {
    format!("PreToolUse:Bash hook error: [{command}]: {what}; blocking because onFailure is \"block\"")
}

#[tokio::test]
async fn block_reason_has_command_and_raw_stderr() {
    let command = "echo one >&2; echo two >&2; exit 1";
    let outcome = run(vec![hook(command, HookOnFailure::Block)]).await;
    assert_eq!(reason(&outcome), format!("{}\none\ntwo", first_line(command, "failed")));
    assert!(outcome.failures.is_empty(), "阻擋的失敗不另發放行提示");
}

#[tokio::test]
async fn block_reason_without_stderr_names_exit_code() {
    let outcome = run(vec![hook("exit 7", HookOnFailure::Block)]).await;
    assert_eq!(reason(&outcome), format!("{}\nexit code 7, no stderr output", first_line("exit 7", "failed")));
}

#[tokio::test]
async fn timeout_blocks_with_timed_out() {
    let mut slow = hook("sleep 5", HookOnFailure::Block);
    slow.timeout = HookTimeout::After(Duration::from_millis(100));
    assert_eq!(reason(&run(vec![slow]).await), first_line("sleep 5", "timed out"));
}

/// stderr 寫著 timed out 的一般失敗不得被當成逾時。
#[tokio::test]
async fn timeout_is_not_detected_from_text() {
    let command = "echo 'hook timed out after 1s' >&2; exit 1";
    let outcome = run(vec![hook(command, HookOnFailure::Block)]).await;
    assert!(reason(&outcome).starts_with(&first_line(command, "failed")));
}

#[tokio::test]
async fn invalid_decision_and_unsupported_type_block() {
    let maybe = r#"echo '{"hookSpecificOutput":{"permissionDecision":"maybe"}}'"#;
    let outcome = run(vec![hook(maybe, HookOnFailure::Block)]).await;
    assert!(reason(&outcome).contains("permissionDecision \"maybe\""));

    let mut prompt = hook("", HookOnFailure::Block);
    prompt.kind = "prompt".to_string();
    let outcome = run(vec![prompt]).await;
    assert!(reason(&outcome).contains("unsupported hook type \"prompt\""));
}

#[tokio::test]
async fn later_block_reports_its_own_failure() {
    let list = vec![hook("echo A >&2; exit 1", HookOnFailure::Continue), hook("echo B >&2; exit 1", HookOnFailure::Block)];
    let outcome = run(list).await;
    assert_eq!(reason(&outcome), format!("{}\nB", first_line("echo B >&2; exit 1", "failed")));
    assert_eq!(outcome.failures, ["PreToolUse:Bash hook failed\nhook failed with exit code 1: A"]);
}

#[tokio::test]
async fn successful_paths_ignore_on_failure() {
    let outcome = run(vec![hook("exit 0", HookOnFailure::Block), hook("echo '{not json'", HookOnFailure::Block)]).await;
    assert_eq!(outcome.decision, PreToolUseDecision::Unset);
    let outcome = run(vec![hook("echo no >&2; exit 2", HookOnFailure::Continue)]).await;
    assert_eq!(outcome.decision, PreToolUseDecision::Deny("no".to_string()));
    assert!(!outcome.denied_by_failure);
}

#[tokio::test]
async fn stop_failure_is_allowed_even_with_block() {
    let mut slow = hook("sleep 5", HookOnFailure::Block);
    slow.timeout = HookTimeout::After(Duration::from_millis(100));
    let hooks = hooks("Stop", vec![hook("exit 1", HookOnFailure::Block), slow]);
    assert_eq!(hooks.run_stop(StopInput { session_id: "sess", cwd: "/tmp", paths: HookPaths::default(), ..Default::default() }).await, StopOutcome::default());
}
