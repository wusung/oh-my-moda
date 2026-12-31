use super::*;
use crate::Hooks;
use oh_my_moda_config::settings::{HookMatcher, Settings};
use std::time::Duration;

const EVENT: &str = "PreCompact";
const BLOCK: &str = r#"{"decision":"block","reason":"RB"}"#;

fn hook(command: &str, block: bool) -> HookCommand {
    let on_failure = if block { "block" } else { "continue" };
    serde_json::from_value(json!({"type": "command", "command": command, "onFailure": on_failure})).unwrap()
}

fn exited(code: i32, stdout: &str) -> HookOutcome {
    let (stdout, stderr) = (stdout.to_string(), "ERR".to_string());
    match code {
        0 => HookOutcome::Success { stdout },
        2 => HookOutcome::Exit2 { stdout, stderr },
        code => HookOutcome::Exited { code: Some(code), stdout, stderr },
    }
}

/// 單一 hook 合併後的結果；`on_failure` 為是否設了 `onFailure: "block"`。
fn one(outcome: HookOutcome, on_failure: bool) -> PreCompactOutcome {
    let mut merged = PreCompactOutcome::default();
    merged.add(judge(&hook("check", on_failure), outcome, false), |_| true);
    merged
}

fn input<'a>(trigger: &'a str, agent: Option<(&'a str, &'a str)>) -> PreCompactInput<'a> {
    PreCompactInput {
        session: PostToolSession {
            session_id: "sess",
            cwd: "/tmp",
            scratchpad_dir: None,
            transcript_path: None,
            permission_mode: "default",
            agent,
        },
        trigger,
        custom_instructions: None,
    }
}

async fn run(hooks: Vec<HookCommand>, input: PreCompactInput<'_>) -> PreCompactOutcome {
    let mut settings = Settings::default();
    settings.hooks.hooks.insert(EVENT.to_string(), vec![HookMatcher { hooks, ..Default::default() }]);
    Hooks::new(settings).run_pre_compact(input).await
}

fn blocked(reason: &str) -> Option<String> {
    Some(format!("Compaction blocked by PreCompact hook: {reason}"))
}

#[test]
fn block_applies_on_every_exit_code() {
    for code in [0, 1, 2] {
        let got = one(exited(code, BLOCK), false);
        assert_eq!(got.blocked, blocked("[check]: RB"), "{code}");
        assert!(got.instructions.is_empty(), "{code}");
        assert!(got.failures.is_empty(), "{code}");
    }
    let no_reason = one(exited(0, r#"{"decision":"block"}"#), false);
    assert_eq!(no_reason.blocked, blocked("[check]: Blocked by hook"));
}

#[test]
fn exit_2_blocks_with_stderr() {
    for stdout in ["", "text", r#"{"continue":"no"}"#, r#"{"systemMessage":""}"#] {
        assert_eq!(one(exited(2, stdout), false).blocked, blocked("[check]: ERR"), "{stdout}");
    }
    let silent = HookOutcome::Exit2 { stdout: String::new(), stderr: " ".into() };
    assert_eq!(one(silent, false).blocked, blocked("[check]: No stderr output"));
    // 壞 JSON + exit 2 也擋下。
    assert_eq!(one(exited(2, "not json"), false).blocked, blocked("[check]: ERR"));
}

#[test]
fn exit_1_non_block_stdout_is_failure_unless_on_failure_block() {
    // 沒設 onFailure，stdout 不是 block 決定 → failures 有一項，不擋下。
    let got = one(exited(1, "text"), false);
    assert!(got.blocked.is_none());
    assert_eq!(got.failures.len(), 1);
    assert!(got.instructions.is_empty());
    // 設了 onFailure: "block"，stdout 是純文字（不是 block 決定）→ 擋下，原因含 blocking because onFailure is "block"。
    let got = one(exited(1, "text"), true);
    let b = got.blocked.as_deref().unwrap();
    assert!(b.contains("[check]:") && b.contains("blocking because onFailure is \"block\""), "{b}");
    assert!(got.failures.is_empty());
}

#[test]
fn timeout_behaves_like_exit_1() {
    let got = one(HookOutcome::TimedOut(Duration::from_secs(1)), false);
    assert!(got.blocked.is_none());
    assert_eq!(got.failures.len(), 1);
    let got = one(HookOutcome::TimedOut(Duration::from_secs(1)), true);
    assert!(got.blocked.is_some());
    assert!(got.failures.is_empty());
}

#[test]
fn plain_text_becomes_instructions() {
    let got = one(exited(0, "HKTEXT"), false);
    assert!(got.blocked.is_none());
    assert_eq!(got.instructions, vec!["HKTEXT".to_string()]);
    // JSON 欄位不加入摘要指示。
    assert_eq!(one(exited(0, r#"{"continue":false}"#), false).instructions, Vec::<String>::new());
    assert_eq!(one(exited(0, r#"{"systemMessage":"SYS"}"#), false).instructions, Vec::<String>::new());
    let added = r#"{"hookSpecificOutput":{"hookEventName":"PreCompact","additionalContext":"CTX"}}"#;
    assert_eq!(one(exited(0, added), false).instructions, Vec::<String>::new());
    // 空 stdout 不加入。
    assert_eq!(one(exited(0, ""), false).instructions, Vec::<String>::new());
    assert_eq!(one(exited(0, " \n"), false).instructions, Vec::<String>::new());
}

#[test]
fn long_text_is_truncated() {
    let text = "x".repeat(10_000);
    assert_eq!(one(exited(0, &text), false).instructions, vec![text]);
    let long = "x".repeat(10_001);
    let got = one(exited(0, &long), false);
    assert_eq!(got.instructions.len(), 1);
    assert!(got.instructions[0].starts_with(&"x".repeat(10_000)));
    assert!(got.instructions[0].contains("first 10000 of 10001 characters"));
}

#[tokio::test]
async fn two_blocks_take_first_in_configuration_order() {
    let hook1 = hook(r#"echo '{"decision":"block","reason":"FIRST"}'"#, false);
    let hook2 = hook(r#"echo '{"decision":"block","reason":"SECOND"}'"#, false);
    let got = run(vec![hook1, hook2], input("auto", None)).await;
    let message = got.blocked.unwrap();
    assert!(message.ends_with("]: FIRST"), "{message}");
    assert_eq!(got.instructions, Vec::<String>::new());
}

#[test]
fn matcher_selects_the_trigger() {
    // matcher 空白時 manual 與 auto 都為真。
    let mut settings = Settings::default();
    settings.hooks.hooks.insert(
        EVENT.to_string(),
        vec![HookMatcher { matcher: String::new(), hooks: vec![hook("exit 2", false)] }],
    );
    assert!(Hooks::new(settings.clone()).has_pre_compact("manual"));
    assert!(Hooks::new(settings).has_pre_compact("auto"));

    // matcher manual：manual 為真，auto 為假。
    let mut settings = Settings::default();
    settings.hooks.hooks.insert(
        EVENT.to_string(),
        vec![HookMatcher { matcher: "manual".to_string(), hooks: vec![hook("exit 2", false)] }],
    );
    assert!(Hooks::new(settings.clone()).has_pre_compact("manual"));
    assert!(!Hooks::new(settings).has_pre_compact("auto"));
}

#[test]
fn payload_has_the_trigger_and_the_agent() {
    let main = payload(&input("auto", None));
    assert_eq!(main["hook_event_name"], EVENT);
    assert_eq!(main["trigger"], "auto");
    assert_eq!(main.get("custom_instructions"), Some(&Value::Null));
    assert!(main.get("agent_id").is_none() && main.get("agent_type").is_none());

    let sub = payload(&PreCompactInput { custom_instructions: Some("FOO"), ..input("manual", Some(("agent-1", "zt"))) });
    assert_eq!((&sub["trigger"], &sub["custom_instructions"]), (&json!("manual"), &json!("FOO")));
    assert_eq!((&sub["agent_id"], &sub["agent_type"]), (&json!("agent-1"), &json!("zt")));
}

#[test]
fn has_pre_compact_needs_a_configured_hook() {
    assert!(!Hooks::new(Settings::default()).has_pre_compact("auto"));
    let mut settings = Settings::default();
    settings.hooks.hooks.insert(EVENT.to_string(), vec![HookMatcher { matcher: String::new(), hooks: vec![hook("true", false)] }]);
    assert!(Hooks::new(settings).has_pre_compact("auto"));
}
