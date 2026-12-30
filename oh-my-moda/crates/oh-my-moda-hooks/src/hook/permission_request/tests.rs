use super::*;
use crate::Hooks;
use oh_my_moda_config::settings::{HookMatcher, Settings};
use serde_json::json;
use std::time::Duration;

fn hook(command: &str, block: bool) -> HookCommand {
    let on_failure = if block { "block" } else { "continue" };
    serde_json::from_value(json!({"type": "command", "command": command, "onFailure": on_failure})).unwrap()
}

fn exited(code: i32, stdout: &str) -> HookOutcome {
    let stderr = "ERR".to_string();
    match code {
        0 => HookOutcome::Success { stdout: stdout.to_string() },
        2 => HookOutcome::Exit2 { stdout: stdout.to_string(), stderr },
        code => HookOutcome::Exited { code: Some(code), stdout: stdout.to_string(), stderr },
    }
}

fn session() -> PostToolSession<'static> {
    PostToolSession {
        session_id: "sess",
        cwd: "/tmp",
        scratchpad_dir: None,
        transcript_path: None,
        permission_mode: "default",
        agent: None,
    }
}

async fn run(hooks: Vec<HookCommand>) -> PermissionRequestOutcome {
    let call = PermissionRequestInput { tool: "Bash", input: &json!({"command": "touch m1"}) };
    let mut settings = Settings::default();
    settings.hooks.hooks.insert(EVENT.to_string(), vec![HookMatcher { hooks, ..Default::default() }]);
    Hooks::new(settings).run_permission_request(session(), call).await
}

/// 有 tokio 執行緒的 `run`：`run_permission_request` 會啟動行程並 `tokio::spawn`
/// 寫 stdin，必須在執行緒上跑。
fn run_blocking(hooks: Vec<HookCommand>) -> PermissionRequestOutcome {
    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap();
    rt.block_on(run(hooks))
}

/// 單一 hook 的判定（繞過行程啟動，直接驗證 judge 邏輯）。
fn one(outcome: HookOutcome, block: bool) -> HookVerdict {
    judge(&hook("check", block), outcome, false)
}

#[test]
fn allow_runs_on_exit_0_1_2() {
    let allow = r#"{"hookSpecificOutput":{"hookEventName":"PermissionRequest","decision":"allow"}}"#;
    for code in [0, 1, 2] {
        let verdict = one(exited(code, allow), false);
        assert_eq!(
            verdict.answer,
            Some(PermissionAnswer::Allow { updated_input: None }),
            "exit {code}"
        );
        assert!(verdict.failure.is_none(), "exit {code}: {:?}", verdict.failure);
    }
}

#[test]
fn deny_gives_default_message() {
    let deny = r#"{"hookSpecificOutput":{"hookEventName":"PermissionRequest","decision":"deny"}}"#;
    let verdict = one(exited(0, deny), false);
    assert_eq!(
        verdict.answer,
        Some(PermissionAnswer::Deny { message: "Permission denied by hook".to_string(), interrupt: false })
    );
    assert!(verdict.failure.is_none());
}

#[test]
fn deny_uses_hook_message_and_interrupt() {
    let deny = r#"{"hookSpecificOutput":{"hookEventName":"PermissionRequest","decision":"deny","message":"nope","interrupt":true}}"#;
    let verdict = one(exited(5, deny), false); // 非 0 結束碼，合法的 deny 仍生效
    assert_eq!(
        verdict.answer,
        Some(PermissionAnswer::Deny { message: "nope".to_string(), interrupt: true })
    );
    assert!(verdict.failure.is_none());
}

#[test]
fn no_decision_outputs_are_ignored() {
    for stdout in [
        r#"{"hookSpecificOutput":{"hookEventName":"PermissionRequest","decision":"ALLOW"}}"#,
        r#"{"decision":"approve"}"#,
        r#"{"hookSpecificOutput":{"hookEventName":"PermissionRequest","permissionDecision":"allow"}}"#,
        r#"{"hookSpecificOutput":{"decision":"deny"}}"#,
    ] {
        let verdict = one(exited(0, stdout), false);
        assert_eq!(verdict.answer, None, "{stdout}");
        assert!(verdict.failure.is_none(), "{stdout}: {:?}", verdict.failure);
    }
}

#[test]
fn mixed_text_is_not_a_decision_and_is_warned_once() {
    let verdict = one(exited(0, "note {\"decision\":\"deny\"}"), false);
    assert_eq!(verdict.answer, None);
    assert!(verdict.failure.is_none());
    assert!(verdict.warning.unwrap().contains("is not a single JSON object"));
}

#[test]
fn exit_2_without_decision_is_not_a_failure() {
    let verdict = one(exited(2, "plain text"), false);
    assert_eq!(verdict.answer, None);
    assert!(verdict.failure.is_none());
}

#[test]
fn non_zero_exit_without_decision_is_a_failure() {
    let verdict = one(exited(1, "plain text"), false);
    assert_eq!(verdict.answer, None);
    assert!(verdict.failure.is_some(), "{:?}", verdict.failure);
}

#[test]
fn timed_out_is_a_failure() {
    let verdict = one(HookOutcome::TimedOut(Duration::from_secs(1)), false);
    assert_eq!(verdict.answer, None);
    assert!(verdict.failure.is_some());
}

#[test]
fn exit_3_allows_without_block() {
    let allow = r#"{"hookSpecificOutput":{"hookEventName":"PermissionRequest","decision":"allow"}}"#;
    let verdict = one(exited(3, allow), false);
    assert_eq!(verdict.answer, Some(PermissionAnswer::Allow { updated_input: None }));
    assert!(verdict.failure.is_none());
}

#[test]
fn exit_3_allows_denied_with_block() {
    let allow = r#"{"hookSpecificOutput":{"hookEventName":"PermissionRequest","decision":"allow"}}"#;
    let verdict = one(exited(3, allow), true);
    assert!(matches!(verdict.answer, Some(PermissionAnswer::Deny { .. })));
    assert!(verdict.failure.is_none());
}

#[test]
fn exit_3_deny_still_denies() {
    let deny = r#"{"hookSpecificOutput":{"hookEventName":"PermissionRequest","decision":"deny","message":"blocked"}}"#;
    let verdict = one(exited(3, deny), false);
    assert_eq!(verdict.answer, Some(PermissionAnswer::Deny { message: "blocked".to_string(), interrupt: false }));
}

#[test]
fn updated_input_must_be_an_object() {
    let verdict = one(exited(0, r#"{"hookSpecificOutput":{"hookEventName":"PermissionRequest","decision":"allow","updatedInput":"nope"}}"#), false);
    assert_eq!(verdict.answer, None);
    assert!(verdict.failure.is_some(), "{:?}", verdict.failure);
}

#[test]
fn message_must_be_a_string() {
    let verdict = one(exited(0, r#"{"hookSpecificOutput":{"hookEventName":"PermissionRequest","decision":"deny","message":123}}"#), false);
    assert_eq!(verdict.answer, None);
    assert!(verdict.failure.is_some());
}

#[test]
fn multiple_allow_take_the_last_updated_input() {
    let out = run_blocking(vec![
        hook(r#"{"hookSpecificOutput":{"hookEventName":"PermissionRequest","decision":"allow","updatedInput":{"command":"m1"}}}"#, false),
        hook(r#"{"hookSpecificOutput":{"hookEventName":"PermissionRequest","decision":"allow","updatedInput":{"command":"m2"}}}"#, false),
        hook(r#"{"hookSpecificOutput":{"hookEventName":"PermissionRequest","decision":"allow","updatedInput":{"command":"m3"}}}"#, false),
    ]);
    assert_eq!(
        out.answer,
        Some(PermissionAnswer::Allow { updated_input: Some(json!({"command": "m3"})) })
    );
    assert!(out.failures.is_empty(), "{:?}", out.failures);
}

/// `deny` 優先於 `allow`（不等慢的 hook；整合測試再驗證總時間小於 10 秒）。
#[test]
fn deny_wins_over_an_allow_hook() {
    let out = run_blocking(vec![
        hook(r#"{"hookSpecificOutput":{"hookEventName":"PermissionRequest","decision":"allow"}}"#, false),
        hook(r#"{"hookSpecificOutput":{"hookEventName":"PermissionRequest","decision":"deny","message":"blocked"}}"#, false),
    ]));
    assert_eq!(
        out.answer,
        Some(PermissionAnswer::Deny { message: "blocked".to_string(), interrupt: false })
    );
    assert!(out.failures.is_empty());
}

#[test]
fn no_matching_hook_means_no_decision() {
    let mut settings = Settings::default();
    settings.hooks.hooks.insert("PostToolUse".to_string(), vec![HookMatcher { hooks: vec![hook("cat", false)], ..Default::default() }]);
    let call = PermissionRequestInput { tool: "Bash", input: &json!({"command": "touch m1"}) };
    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap();
    let out = rt.block_on(Hooks::new(settings).run_permission_request(session(), call));
    assert_eq!(out.answer, None);
    assert!(out.failures.is_empty() && out.warnings.is_empty() && out.system_messages.is_empty());
}
