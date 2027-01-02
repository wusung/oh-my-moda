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

/// 單一 hook 的判定（繞過行程啟動，直接驗證 judge 邏輯）。
fn one(outcome: HookOutcome, block: bool) -> HookVerdict {
    judge(&hook("check", block), outcome)
}

#[test]
fn allow_runs_on_exit_0_1_2() {
    let allow = r#"{"hookSpecificOutput":{"hookEventName":"PermissionRequest","decision":{"behavior":"allow"}}}"#;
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
    let deny = r#"{"hookSpecificOutput":{"hookEventName":"PermissionRequest","decision":{"behavior":"deny"}}}"#;
    let verdict = one(exited(0, deny), false);
    assert_eq!(
        verdict.answer,
        Some(PermissionAnswer::Deny { message: "Permission denied by hook".to_string(), interrupt: false })
    );
    assert!(verdict.failure.is_none());
}

#[test]
fn deny_uses_hook_message_and_interrupt() {
    let deny = r#"{"hookSpecificOutput":{"hookEventName":"PermissionRequest","decision":{"behavior":"deny","message":"nope","interrupt":true}}}"#;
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
        r#"{"hookSpecificOutput":{"hookEventName":"PermissionRequest","decision":{"behavior":"ALLOW"}}}"#,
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
fn old_string_decision_is_a_failure() {
    // 舊的 `"decision":"allow"` 字串格式：decision 非物件 → 型別錯誤，失敗、沒有決策。
    let stdout = r#"{"hookSpecificOutput":{"hookEventName":"PermissionRequest","decision":"allow"}}"#;
    let verdict = one(exited(0, stdout), false);
    assert_eq!(verdict.answer, None);
    assert!(verdict.failure.is_some(), "{:?}", verdict.failure);
}

#[test]
fn mixed_text_general_text_no_warning() {
    let verdict = one(exited(0, "just plain text"), false);
    assert_eq!(verdict.answer, None);
    assert!(verdict.failure.is_none());
    assert!(verdict.warning.is_none());
}

#[test]
fn mixed_text_with_decision_is_warned() {
    let verdict = one(
        exited(0, r#"note {"hookSpecificOutput":{"hookEventName":"PermissionRequest","decision":{"behavior":"deny"}}}"#),
        false,
    );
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
fn failures_contain_stderr() {
    let verdict = one(exited(1, "plain text"), false);
    let detail = verdict.failure.unwrap();
    assert!(detail.contains("exit code 1"), "{detail}");
    assert!(detail.contains("ERR"), "{detail}");
}

#[test]
fn timed_out_is_a_failure() {
    let verdict = one(HookOutcome::TimedOut(Duration::from_secs(1)), false);
    assert_eq!(verdict.answer, None);
    assert!(verdict.failure.is_some());
}

#[test]
fn exit_3_allows_without_block() {
    let allow = r#"{"hookSpecificOutput":{"hookEventName":"PermissionRequest","decision":{"behavior":"allow"}}}"#;
    let verdict = one(exited(3, allow), false);
    assert_eq!(verdict.answer, Some(PermissionAnswer::Allow { updated_input: None }));
    assert!(verdict.failure.is_none());
}

#[test]
fn exit_3_allows_denied_with_block() {
    let allow = r#"{"hookSpecificOutput":{"hookEventName":"PermissionRequest","decision":{"behavior":"allow"}}}"#;
    let verdict = one(exited(3, allow), true);
    assert!(matches!(verdict.answer, Some(PermissionAnswer::Deny { .. })));
    assert!(verdict.failure.is_none());
}

/// `onFailure: "block"` 只擋失敗：exit 1 是失敗，exit 2 不是。
#[test]
fn block_applies_to_exit_1_but_not_exit_2() {
    let allow = r#"{"hookSpecificOutput":{"hookEventName":"PermissionRequest","decision":{"behavior":"allow"}}}"#;
    assert!(matches!(one(exited(1, allow), true).answer, Some(PermissionAnswer::Deny { .. })));
    assert_eq!(one(exited(2, allow), true).answer, Some(PermissionAnswer::Allow { updated_input: None }));
}

/// 呼叫端傳 ommd 的工具名稱；matcher 與輸入用 Claude Code 的名稱。
#[tokio::test]
async fn tool_names_are_converted_for_the_matcher_and_the_input() {
    let command = r#"input=$(cat); case "$input" in *'"tool_name":"Bash"'*) printf '{"hookSpecificOutput":{"hookEventName":"PermissionRequest","decision":{"behavior":"allow"}}}';; esac"#;
    let mut settings = Settings::default();
    let group = HookMatcher { matcher: "Bash".into(), hooks: vec![hook(command, false)], ..Default::default() };
    settings.hooks.hooks.insert(EVENT.to_string(), vec![group]);
    let hooks = Hooks::new(settings);
    assert!(hooks.has_permission_request("bash") && !hooks.has_permission_request("read"));
    let call = PermissionRequestInput { tool: "bash", input: &json!({"command": "touch m1"}) };
    let out = hooks.run_permission_request(session(), call).await;
    assert_eq!(out.answer, Some(PermissionAnswer::Allow { updated_input: None }), "{:?}", out.failures);
}

#[test]
fn exit_3_deny_still_denies() {
    let deny = r#"{"hookSpecificOutput":{"hookEventName":"PermissionRequest","decision":{"behavior":"deny","message":"blocked"}}}"#;
    let verdict = one(exited(3, deny), false);
    assert_eq!(verdict.answer, Some(PermissionAnswer::Deny { message: "blocked".to_string(), interrupt: false }));
}

#[test]
fn updated_input_must_be_an_object() {
    let verdict = one(
        exited(0, r#"{"hookSpecificOutput":{"hookEventName":"PermissionRequest","decision":{"behavior":"allow","updatedInput":"nope"}}}"#),
        false,
    );
    assert_eq!(verdict.answer, None);
    assert!(verdict.failure.is_some(), "{:?}", verdict.failure);
}

#[test]
fn message_must_be_a_string() {
    let verdict = one(
        exited(0, r#"{"hookSpecificOutput":{"hookEventName":"PermissionRequest","decision":{"behavior":"deny","message":123}}}"#),
        false,
    );
    assert_eq!(verdict.answer, None);
    assert!(verdict.failure.is_some());
}

#[test]
fn system_message_is_recorded() {
    let stdout = r#"{"hookSpecificOutput":{"hookEventName":"PermissionRequest","decision":{"behavior":"allow"}},"systemMessage":"hi"}"#;
    let verdict = one(exited(0, stdout), false);
    assert_eq!(verdict.system_message.as_deref(), Some("hi"));
}

#[test]
fn system_message_type_error_is_a_failure() {
    let stdout = r#"{"hookSpecificOutput":{"hookEventName":"PermissionRequest","decision":{"behavior":"deny"}},"systemMessage":123}"#;
    let verdict = one(exited(0, stdout), false);
    assert_eq!(verdict.answer, None);
    assert!(verdict.failure.is_some(), "{:?}", verdict.failure);
}

#[test]
fn exited_none_with_block_is_deny() {
    // 被訊號終止（code None）：直接算失敗，不看 stdout；onFailure block 時拒絕。
    let stdout = r#"{"hookSpecificOutput":{"hookEventName":"PermissionRequest","decision":{"behavior":"allow"}}}"#;
    let verdict = judge(
        &hook("check", true),
        HookOutcome::Exited { code: None, stdout: stdout.to_string(), stderr: "killed".to_string() },
    );
    assert!(matches!(verdict.answer, Some(PermissionAnswer::Deny { .. })));
    assert!(verdict.failure.is_none());
}

#[test]
fn exit_2_with_only_stderr_is_not_a_failure() {
    // exit 2 沒有決策：不算失敗，不給決策（與 PreToolUse 不同，PermissionRequest 不採 missing_script）。
    let verdict = judge(
        &hook("check", false),
        HookOutcome::Exit2 {
            stdout: String::new(),
            stderr: "python3: can't open file 'x.py': No such file or directory".to_string(),
        },
    );
    assert_eq!(verdict.answer, None);
    assert!(verdict.failure.is_none(), "{:?}", verdict.failure);
}

#[test]
fn exit_1_no_decision_with_system_message_is_failure() {
    // 結束碼 1、沒有決策：失敗；system_message（最外層）仍有值。
    let stdout = r#"{"systemMessage":"hook died","hookSpecificOutput":{"hookEventName":"PermissionRequest"}}"#;
    let verdict = judge(
        &hook("check", false),
        HookOutcome::Exited { code: Some(1), stdout: stdout.to_string(), stderr: "ERR".to_string() },
    );
    assert_eq!(verdict.answer, None);
    assert!(verdict.failure.is_some(), "{:?}", verdict.failure);
    assert_eq!(verdict.system_message.as_deref(), Some("hook died"));
}

fn decision(body: Value) -> String {
    json!({"hookSpecificOutput": {"hookEventName": EVENT, "decision": body}}).to_string()
}

fn allow_with(command: Option<&str>) -> String {
    match command {
        Some(c) => decision(json!({"behavior": "allow", "updatedInput": {"command": c}})),
        None => decision(json!({"behavior": "allow"})),
    }
}

/// 執行兩個 hook，`first` 一定先完成：它記下自己的 PID，另一個等到該行程被回收才輸出。
/// `first_is_last` 控制 `first` 在設定中排後面或前面。
async fn run_in_order(first: &str, second: &str, first_is_last: bool) -> PermissionRequestOutcome {
    let dir = tempfile::tempdir().unwrap();
    let pid = dir.path().join("pid");
    let pid = pid.display();
    let first = hook(&format!("echo $$ > {pid}.tmp; mv {pid}.tmp {pid}; printf '%s' '{first}'"), false);
    let second = hook(
        &format!("until [ -s {pid} ] && ! kill -0 \"$(cat {pid})\" 2>/dev/null; do sleep 0.01; done; printf '%s' '{second}'"),
        false,
    );
    run(if first_is_last { vec![second, first] } else { vec![first, second] }).await
}

#[tokio::test]
async fn multiple_allow_take_the_first_finished_rewrite() {
    for first_is_last in [true, false] {
        let out = run_in_order(&allow_with(Some("fast")), &allow_with(Some("slow")), first_is_last).await;
        assert_eq!(
            out.answer,
            Some(PermissionAnswer::Allow { updated_input: Some(json!({"command": "fast"})) }),
            "first_is_last={first_is_last}"
        );
        assert!(out.failures.is_empty(), "{:?}", out.failures);
    }
}

#[tokio::test]
async fn a_later_rewrite_is_dropped_when_the_first_allow_has_none() {
    for first_is_last in [true, false] {
        let out = run_in_order(&allow_with(None), &allow_with(Some("slow")), first_is_last).await;
        assert_eq!(out.answer, Some(PermissionAnswer::Allow { updated_input: None }), "first_is_last={first_is_last}");
    }
}

#[tokio::test]
async fn a_later_deny_beats_the_first_allow() {
    let deny = decision(json!({"behavior": "deny", "message": "late"}));
    let out = run_in_order(&allow_with(None), &deny, true).await;
    assert_eq!(out.answer, Some(PermissionAnswer::Deny { message: "late".to_string(), interrupt: false }));
}

/// `deny` 優先於 `allow`（不等慢的 hook：sleep 30 的 allow 尚未完成時 deny 已回來，
/// 整合後總時間必須小於 10 秒）。
#[tokio::test]
async fn deny_wins_over_an_allow_hook() {
    let allow = r#"{"hookSpecificOutput":{"hookEventName":"PermissionRequest","decision":{"behavior":"allow"}}}"#;
    let deny = r#"{"hookSpecificOutput":{"hookEventName":"PermissionRequest","decision":{"behavior":"deny","message":"blocked"}}}"#;
    let start = std::time::Instant::now();
    let out = run(vec![
        hook(&format!("sleep 30; printf '%s' '{allow}'"), false),
        hook(&format!("printf '%s' '{deny}'"), false),
    ]).await;
    let elapsed = start.elapsed();
    assert!(elapsed < Duration::from_secs(10), "took {elapsed:?}");
    assert_eq!(
        out.answer,
        Some(PermissionAnswer::Deny { message: "blocked".to_string(), interrupt: false })
    );
    assert!(out.failures.is_empty());
}

#[tokio::test]
async fn no_matching_hook_means_no_decision() {
    let mut settings = Settings::default();
    settings.hooks.hooks.insert("PostToolUse".to_string(), vec![HookMatcher { hooks: vec![hook("cat", false)], ..Default::default() }]);
    let call = PermissionRequestInput { tool: "Bash", input: &json!({"command": "touch m1"}) };
    let out = Hooks::new(settings).run_permission_request(session(), call).await;
    assert_eq!(out.answer, None);
    assert!(out.failures.is_empty() && out.warnings.is_empty() && out.system_messages.is_empty());
}

#[tokio::test]
async fn mixed_text_warned_once_only() {
    let stdout = r#"note {"hookSpecificOutput":{"hookEventName":"PermissionRequest","decision":{"behavior":"deny"}}}"#;
    let out1 = run(vec![hook(&format!("printf '%s' '{stdout}'"), false)]).await;
    assert!(out1.warnings.iter().any(|w| w.contains("is not a single JSON object")), "{:?}", out1.warnings);
    // 同一會話第二次：first_time 已過，不再警告。
    let out2 = run(vec![hook(&format!("printf '%s' '{stdout}'"), false)]).await;
    assert!(out2.warnings.is_empty(), "{:?}", out2.warnings);
}

#[tokio::test]
async fn updated_permissions_warned_every_time() {
    let stdout = r#"{"hookSpecificOutput":{"hookEventName":"PermissionRequest","decision":{"behavior":"allow","updatedPermissions":["x"]}}}"#;
    let out1 = run(vec![hook(&format!("printf '%s' '{stdout}'"), false)]).await;
    assert_eq!(out1.answer, Some(PermissionAnswer::Allow { updated_input: None }));
    assert_eq!(out1.warnings, vec!["updatedPermissions is not supported yet and was ignored"]);
    // 不經過 first_time：每次都警告。
    let out2 = run(vec![hook(&format!("printf '%s' '{stdout}'"), false)]).await;
    assert_eq!(out2.warnings, vec!["updatedPermissions is not supported yet and was ignored"]);
}
