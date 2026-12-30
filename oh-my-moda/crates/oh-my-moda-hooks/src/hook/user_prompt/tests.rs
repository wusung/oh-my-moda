use super::*;
use crate::Hooks;
use oh_my_moda_config::settings::{HookMatcher, Settings};
use std::time::{Duration, Instant};

const PROMPT: &str = "SECRET-PROMPT";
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
fn one(outcome: HookOutcome, on_failure: bool) -> UserPromptOutcome {
    let mut merged = UserPromptOutcome::default();
    merged.add(judge(&hook("check", on_failure), outcome, false), PROMPT, |_| true);
    merged
}

fn specific(fields: Value) -> String {
    let mut fields = fields;
    fields["hookEventName"] = json!(EVENT);
    json!({ "hookSpecificOutput": fields }).to_string()
}

fn blocked(reason: &str) -> Option<String> {
    Some(format!("UserPromptSubmit operation blocked by hook:\n{reason}\n\nOriginal prompt: {PROMPT}"))
}

fn context(plain: bool, text: &str) -> Vec<PromptContext> {
    vec![PromptContext { plain, text: text.to_string() }]
}

async fn run(hooks: Vec<HookCommand>, input: UserPromptInput<'_>) -> UserPromptOutcome {
    let mut settings = Settings::default();
    settings.hooks.hooks.insert(EVENT.to_string(), vec![HookMatcher { hooks, ..Default::default() }]);
    Hooks::new(settings).run_user_prompt(input).await
}

fn input() -> UserPromptInput<'static> {
    UserPromptInput { session_id: "sess", cwd: "/tmp", permission_mode: "default", prompt: PROMPT, ..Default::default() }
}

#[test]
fn stop_and_block_apply_on_every_exit_code() {
    for code in [0, 1, 2] {
        let stop = one(exited(code, r#"{"continue":false,"stopReason":"SR","decision":"block"}"#), false);
        assert_eq!(stop.refusal.as_deref(), Some("Operation stopped by hook: SR"), "{code}");
        assert!(!stop.restore, "{code}");
        let block = one(exited(code, BLOCK), false);
        assert_eq!((block.refusal, block.restore), (blocked("RB"), true), "{code}");
    }
    let stop = one(exited(0, r#"{"continue":false}"#), false);
    assert_eq!(stop.refusal.as_deref(), Some("Operation stopped by hook"));
    assert_eq!(one(exited(0, r#"{"decision":"block"}"#), false).refusal, blocked("Blocked by hook"));
    // hook 自己寫了與內部預設相同的理由時，照原文顯示。
    let same = r#"{"decision":"block","reason":"blocked by UserPromptSubmit hook"}"#;
    assert_eq!(one(exited(0, same), false).refusal, blocked("blocked by UserPromptSubmit hook"));
}

#[test]
fn exit_2_blocks_with_stderr() {
    for stdout in ["", "text", r#"{"continue":"no"}"#, r#"{"systemMessage":""}"#] {
        assert_eq!(one(exited(2, stdout), false).refusal, blocked("[check]: ERR"), "{stdout}");
    }
    let silent = HookOutcome::Exit2 { stdout: String::new(), stderr: " ".into() };
    assert_eq!(one(silent, false).refusal, blocked("[check]: No stderr output"));
}

/// 腳本不存在只在外掛的 hook 算失敗。
#[test]
fn missing_plugin_script_does_not_block() {
    let verdict = |from_plugin| {
        let missing = HookOutcome::Exit2 { stdout: String::new(), stderr: "can't open file 'x.py'".into() };
        judge(&hook("check", false), missing, from_plugin)
    };
    assert!(verdict(true).refusal.is_none() && verdict(true).failure.is_some());
    assert!(verdict(false).refusal.is_some() && verdict(false).failure.is_none());
}

#[test]
fn output_becomes_context() {
    for text in ["  hello \n", "[1]", "3", "{\"decision\":"] {
        let got = one(exited(0, text), false);
        assert_eq!((got.contexts, got.refusal), (context(true, text.trim()), None), "{text}");
    }
    for silent in ["", " \n", "{}"] {
        assert_eq!(one(exited(0, silent), false), UserPromptOutcome::default(), "{silent:?}");
    }
    let added = specific(json!({"additionalContext": "CTX"}));
    assert_eq!(one(exited(0, &added), false).contexts, context(false, "CTX"));
    let other = r#"{"hookSpecificOutput":{"hookEventName":"Stop","additionalContext":"CTX"}}"#;
    assert_eq!(one(exited(0, other), false).contexts, []);
}

/// 其他結束碼：有 `additionalContext` 時採用；設了 `onFailure: "block"` 時仍算失敗。純文字不採用。
#[test]
fn other_exit_codes_are_failures() {
    let added = specific(json!({"additionalContext": "CTX"}));
    let kept = one(exited(1, &added), false);
    assert_eq!((kept.contexts, kept.failures), (context(false, "CTX"), vec![]));
    assert!(one(exited(1, &added), true).refusal.is_some());
    let failed = one(exited(1, "text"), false);
    assert_eq!(failed.failures, ["UserPromptSubmit hook failed\nhook failed with exit code 1: ERR"]);
    assert_eq!((failed.contexts, failed.refusal), (vec![], None));
    let message = one(exited(1, r#"{"systemMessage":"SM"}"#), false);
    assert_eq!((message.system_messages, message.failures.len()), (vec!["SM".to_string()], 1));
}

/// 每一種失敗：預設放行；設了 `onFailure: "block"` 時擋下，不顯示原文也不放回輸入列。
#[test]
fn failures_block_only_with_on_failure() {
    let outcomes = || {
        [
            exited(0, r#"{"continue":"no"}"#),
            exited(0, &specific(json!({"suppressOriginalPrompt": "yes"}))),
            exited(0, &specific(json!({"sessionTitle": 1}))),
            exited(1, ""),
            HookOutcome::Failed { code: None, stderr: "spawn".into() },
            HookOutcome::Exited { code: None, stdout: BLOCK.into(), stderr: String::new() },
            HookOutcome::TimedOut(Duration::from_secs(1)),
        ]
    };
    for outcome in outcomes() {
        let got = one(outcome, false);
        assert_eq!((got.refusal, got.failures.len()), (None, 1), "{:?}", got.failures);
    }
    for outcome in outcomes() {
        let got = one(outcome, true);
        let text = got.refusal.unwrap();
        assert!(text.starts_with("UserPromptSubmit operation blocked by hook:\n[check]: "), "{text}");
        assert!(text.contains("blocking because onFailure is \"block\"") && !text.contains(PROMPT), "{text}");
        assert!(!got.restore && got.failures.is_empty());
    }
}

/// `suppressOriginalPrompt` 只在 `hookSpecificOutput` 內有效。
#[test]
fn original_prompt_can_be_hidden() {
    let hidden = json!({"decision": "block", "reason": "RB",
        "hookSpecificOutput": {"hookEventName": EVENT, "suppressOriginalPrompt": true}});
    let got = one(exited(0, &hidden.to_string()), false);
    assert_eq!(got.refusal.as_deref(), Some("UserPromptSubmit operation blocked by hook:\nRB"));
    assert!(!got.restore);
    let top = json!({"decision": "block", "reason": "RB", "suppressOriginalPrompt": true});
    assert_eq!(one(exited(0, &top.to_string()), false).refusal, blocked("RB"));
}

#[test]
fn system_message_joins_the_refusal() {
    let got = one(exited(0, r#"{"decision":"block","reason":"RB","systemMessage":"SM"}"#), false);
    assert_eq!(got.refusal, blocked("RB\n\nSM"));
    assert_eq!(got.system_messages, Vec::<String>::new());
    assert_eq!(one(exited(0, r#"{"systemMessage":"SM"}"#), false).system_messages, ["SM"]);
}

#[test]
fn block_inside_text_is_sent_as_text_with_a_warning() {
    let text = format!("note {BLOCK}");
    let got = one(exited(0, &text), false);
    assert_eq!((got.contexts, got.refusal), (context(true, &text), None));
    assert!(got.warnings[0].contains("[check]") && got.warnings[0].contains("is ignored"), "{:?}", got.warnings);
    assert_eq!(one(exited(0, "note"), false).warnings, Vec::<String>::new());
}

/// 內容依設定順序，而不是完成順序；兩個 hook 並行執行。
#[tokio::test]
async fn hooks_run_in_parallel_and_merge_in_order() {
    let start = Instant::now();
    let got = run(vec![hook("sleep 1; echo A", false), hook("sleep 1; echo B", false)], input()).await;
    assert!(start.elapsed() < Duration::from_millis(1900), "{:?}", start.elapsed());
    assert_eq!(got.contexts, [context(true, "A"), context(true, "B")].concat());

    let block = |reason: &str| format!("echo '{{\"decision\":\"block\",\"reason\":\"{reason}\"}}'");
    let title = format!("echo '{}'", specific(json!({"sessionTitle": "T", "additionalContext": "CTX"})));
    let slow = format!("sleep 1; {}", block("first"));
    let got = run(vec![hook(&title, false), hook(&slow, false), hook(&block("second"), false)], input()).await;
    assert_eq!(got.refusal, blocked("first"));
    assert_eq!((got.contexts, got.title), (vec![], None));
    assert_eq!(run(vec![hook(&title, false)], input()).await.title.as_deref(), Some("T"));
}

#[tokio::test]
async fn timeout_does_not_block_by_default() {
    for block in [false, true] {
        let on_failure = if block { "block" } else { "continue" };
        let slow = json!({"type": "command", "command": "echo TEXT; sleep 4", "timeout": 1, "onFailure": on_failure});
        let slow: HookCommand = serde_json::from_value(slow).unwrap();
        let got = run(vec![slow], input()).await;
        assert_eq!(got.contexts, []);
        assert_eq!((got.refusal.is_some(), got.failures.len()), (block, usize::from(!block)), "{got:?}");
        assert!(!got.refusal.unwrap_or_default().contains(PROMPT));
    }
}

/// 沒有值的欄位省略，不填 `null`。
#[tokio::test]
async fn hook_receives_the_prompt() {
    let got = run(vec![hook("cat | tr '{}' '()'", false)], input()).await;
    let sent: Value = serde_json::from_str(&got.contexts[0].text.replace('(', "{").replace(')', "}")).unwrap();
    let expected = json!({"hook_event_name": EVENT, "session_id": "sess", "cwd": "/tmp", "permission_mode": "default", "prompt": PROMPT});
    assert_eq!(sent, expected);
    let (dir, file) = (Path::new("/s"), Path::new("/t.jsonl"));
    let full = payload(UserPromptInput { scratchpad_dir: Some(dir), transcript_path: Some(file), session_title: Some("T"), ..input() });
    assert_eq!((&full["scratchpad_dir"], &full["transcript_path"], &full["session_title"]), (&json!("/s"), &json!("/t.jsonl"), &json!("T")));
}

#[test]
fn has_user_prompt_needs_a_configured_hook() {
    assert!(!Hooks::new(Settings::default()).has_user_prompt());
    let mut settings = Settings::default();
    settings.hooks.hooks.insert(EVENT.to_string(), vec![HookMatcher { hooks: vec![hook("true", false)], ..Default::default() }]);
    assert!(Hooks::new(settings).has_user_prompt());
}
