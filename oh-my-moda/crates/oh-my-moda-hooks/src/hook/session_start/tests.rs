use super::*;
use crate::Hooks;
use oh_my_moda_config::settings::{HookMatcher, Settings};
use std::path::Path;

const EVENT: &str = "SessionStart";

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

/// 單一 hook 合併後的結果；`block` 為是否設了 `onFailure: "block"`。
fn one(outcome: HookOutcome, block: bool) -> SessionStartOutcome {
    let mut merged = SessionStartOutcome::default();
    merged.add(&hook("check", block), outcome);
    merged
}

async fn run(hooks: Vec<HookCommand>, matcher: &str, source: &str) -> SessionStartOutcome {
    let mut settings = Settings::default();
    settings.hooks.hooks.insert(EVENT.to_string(), vec![HookMatcher { matcher: matcher.to_string(), hooks, ..Default::default() }]);
    let input = SessionStartInput {
        session_id: "sess",
        cwd: "/tmp",
        scratchpad_dir: None,
        transcript_path: None,
        source,
        model: None,
        session_title: None,
    };
    Hooks::new(settings).run_session_start(input).await
}

#[test]
fn matcher_matches_source() {
    let mut settings = Settings::default();
    settings.hooks.hooks.insert(EVENT.to_string(), vec![HookMatcher { matcher: "resume".to_string(), hooks: vec![hook("x", false)] }]);
    assert!(!Hooks::new(settings.clone()).has_session_start("startup"));
    assert!(Hooks::new(settings).has_session_start("resume"));
}

#[test]
fn has_session_start_needs_a_configured_hook() {
    assert!(!Hooks::new(Settings::default()).has_session_start("startup"));
    let mut settings = Settings::default();
    settings.hooks.hooks.insert(EVENT.to_string(), vec![HookMatcher { matcher: String::new(), hooks: vec![hook("true", false)] }]);
    assert!(Hooks::new(settings).has_session_start("startup"));
}

#[test]
fn plain_text_becomes_context() {
    let got = one(exited(0, "HKTEXT"), false);
    assert_eq!(got.contexts, vec![PromptContext { plain: true, text: "HKTEXT".to_string() }]);
    assert!(got.failures.is_empty() && got.system_messages.is_empty() && got.warnings.is_empty());
}

#[test]
fn additional_context_delivered_on_exit_0_and_exit_1() {
    let ctx = r#"{"hookSpecificOutput":{"hookEventName":"SessionStart","additionalContext":"CTX"}}"#;
    let got = one(exited(0, ctx), false);
    assert_eq!(got.contexts, vec![PromptContext { plain: false, text: "CTX".to_string() }]);
    assert!(got.failures.is_empty() && got.warnings.is_empty());

    let got = one(exited(1, ctx), false);
    assert_eq!(got.contexts, vec![PromptContext { plain: false, text: "CTX".to_string() }]);
    assert!(got.failures.is_empty() && got.warnings.is_empty());
}

#[test]
fn exit_1_plain_text_is_failure_without_content() {
    let got = one(exited(1, "text"), false);
    assert!(got.contexts.is_empty() && got.system_messages.is_empty());
    assert_eq!(got.failures.len(), 1, "{:?}", got.failures);
}

#[test]
fn exit_2_is_always_failure_without_content() {
    for stdout in ["", "text", r#"{"decision":"block"}"#, r#"{"hookSpecificOutput":{"hookEventName":"SessionStart","additionalContext":"CTX"}}"#] {
        let got = one(exited(2, stdout), false);
        assert!(got.contexts.is_empty() && got.system_messages.is_empty(), "{stdout}");
        assert_eq!(got.failures.len(), 1, "{stdout}");
    }
}

#[test]
fn block_and_continue_have_no_effect() {
    for stdout in [r#"{"decision":"block","reason":"RB"}"#, r#"{"continue":false}"#] {
        let got = one(exited(0, stdout), false);
        assert!(got.contexts.is_empty() && got.failures.is_empty() && got.system_messages.is_empty() && got.warnings.is_empty(), "{stdout}");
    }
    // systemMessage 仍會送出，僅 decision/continue 的擋下動作沒作用。
    let got = one(exited(0, r#"{"decision":"block","systemMessage":"SYS"}"#), false);
    assert_eq!(got.system_messages, ["SYS".to_string()]);
    assert!(got.contexts.is_empty() && got.failures.is_empty() && got.warnings.is_empty());
}

#[tokio::test]
async fn http_hook_warns_and_does_not_run() {
    let http = serde_json::from_value::<HookCommand>(json!({"type": "http", "url": "http://127.0.0.1:1/x", "onFailure": "continue"})).unwrap();
    let mut settings = Settings::default();
    settings.hooks.hooks.insert(EVENT.to_string(), vec![HookMatcher { matcher: String::new(), hooks: vec![http], ..Default::default() }]);
    let input = SessionStartInput { session_id: "s", cwd: "/tmp", scratchpad_dir: None, transcript_path: None, source: "startup", model: None, session_title: None };
    let got = Hooks::new(settings).run_session_start(input).await;
    assert!(got.contexts.is_empty() && got.failures.is_empty(), "{:?}", got);
    assert!(got.warnings.iter().any(|w| w.contains("this event supports only command hooks; it will not run")), "{:?}", got.warnings);
}

#[test]
fn unsupported_fields_warn_and_are_ignored() {
    let out = r#"{"hookSpecificOutput":{"initialUserMessage":"x","reloadSkills":"y","sessionTitle":"z","watchPaths":["a"]}}"#;
    let got = one(exited(0, out), false);
    assert!(got.contexts.is_empty() && got.failures.is_empty());
    assert_eq!(got.warnings.len(), 4, "{:?}", got.warnings);
    for key in ["initialUserMessage", "reloadSkills", "sessionTitle", "watchPaths"] {
        assert!(got.warnings.iter().any(|w| w.contains(key) && w.contains("is not supported yet and was ignored")), "{:?}", got.warnings);
    }
}

#[test]
fn payload_contains_provided_fields() {
    let base = SessionStartInput { session_id: "s", cwd: "/tmp", scratchpad_dir: None, transcript_path: None, source: "startup", model: None, session_title: None };
    let got = payload(&base);
    assert_eq!(got, json!({"hook_event_name": "SessionStart", "session_id": "s", "cwd": "/tmp", "source": "startup"}));

    let full = SessionStartInput {
        session_id: "s",
        cwd: "/tmp",
        scratchpad_dir: Some(Path::new("/scratch")),
        transcript_path: Some(Path::new("/transcript.jsonl")),
        source: "resume",
        model: Some("m"),
        session_title: Some("t"),
    };
    let got = payload(&full);
    assert_eq!(got["scratchpad_dir"], "/scratch");
    assert_eq!(got["transcript_path"], "/transcript.jsonl");
    assert_eq!(got["model"], "m");
    assert_eq!(got["session_title"], "t");
    assert_eq!(got["source"], "resume");
}
