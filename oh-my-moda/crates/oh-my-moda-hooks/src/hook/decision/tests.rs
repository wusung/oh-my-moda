use super::*;
use PreToolUseDecision::{Allow, Ask, Defer, Deny, Unset};
use oh_my_moda_config::settings::HookOnFailure;
use serde_json::json;

fn specific(fields: Value) -> String {
    let mut output = json!({"hookSpecificOutput": fields});
    output["hookSpecificOutput"]["hookEventName"] = json!("PreToolUse");
    output.to_string()
}

fn decision(stdout: &str) -> PreToolUseDecision {
    parse(stdout).unwrap().decision
}

#[test]
fn every_decision_value() {
    let with_reason = |d: &str| specific(json!({"permissionDecision": d, "permissionDecisionReason": "why"}));
    assert_eq!(decision(&with_reason("allow")), Allow);
    assert_eq!(decision(&with_reason("ask")), Ask("why".into()));
    assert_eq!(decision(&with_reason("defer")), Defer);
    assert_eq!(decision(&with_reason("deny")), Deny("why".into()));
    assert_eq!(decision(r#" {"decision":"approve"} "#), Allow);
    assert_eq!(decision(r#"{"decision":"block","reason":"no"}"#), Deny("no".into()));
    assert_eq!(decision(r#"{"decision":"block"}"#), Deny("Blocked by hook".into()));
    for plain in ["", "text", "{}", r#"{"decision":null}"#, r#"log {"decision":"block"}"#, "[1]"] {
        assert_eq!(decision(plain), Unset, "{plain}");
    }
}

#[test]
fn values_outside_the_schema_are_failures() {
    for output in [
        r#"{"decision":"allow"}"#.to_string(),
        r#"{"decision":"BLOCK"}"#.to_string(),
        r#"{"hookSpecificOutput":1}"#.to_string(),
        r#"{"hookSpecificOutput":{"permissionDecision":"allow"}}"#.to_string(),
        r#"{"hookSpecificOutput":{"hookEventName":"Stop","updatedInput":{}}}"#.to_string(),
        specific(json!({"permissionDecision": "ALLOW"})),
        specific(json!({"permissionDecision": null})),
        specific(json!({"updatedInput": "text"})),
        specific(json!({"updatedInput": null})),
        // 修正前就算失敗的寫法，設 `"block"` 時要繼續擋下。
        r#"log {"hookSpecificOutput":{"permissionDecision":"maybe"}}"#.to_string(),
    ] {
        assert!(parse(&output).is_err(), "{output}");
    }
}

#[test]
fn a_valid_deny_survives_other_errors() {
    let mut output: Value = serde_json::from_str(&specific(json!({"permissionDecision": "deny", "updatedInput": 1}))).unwrap();
    output["decision"] = json!("maybe");
    assert!(matches!(decision(&output.to_string()), Deny(_)));
    let output = r#"{"decision":"block","hookSpecificOutput":{"permissionDecision":"maybe"}}"#;
    assert!(matches!(decision(output), Deny(_)));
}

#[test]
fn updated_input_is_dropped_with_deny_and_defer() {
    for (d, kept) in [("allow", true), ("ask", true), ("defer", false), ("deny", false)] {
        let verdict = parse(&specific(json!({"permissionDecision": d, "updatedInput": {"a": 1}}))).unwrap();
        assert_eq!(verdict.updated_input.is_some(), kept, "{d}");
    }
}

#[test]
fn exit_code_and_on_failure() {
    let allow = specific(json!({"permissionDecision": "allow"}));
    let exited = |code, stdout: &str| HookOutcome::Exited { code, stdout: stdout.to_string(), stderr: "err".to_string() };
    let hook = |on_failure| HookCommand { command: "x".into(), on_failure, ..Default::default() };
    let (go, block) = (hook(HookOnFailure::Continue), hook(HookOnFailure::Block));
    assert_eq!(judge("Bash", &go, exited(Some(1), &allow), None).decision, Allow);
    let verdict = judge("Bash", &block, exited(Some(1), &allow), None);
    assert!(verdict.by_failure && matches!(verdict.decision, Deny(_)));
    // 沒有決策或被訊號終止時仍是失敗。
    for outcome in [exited(Some(1), ""), exited(Some(1), r#"{"decision":"x"}"#), exited(None, &allow)] {
        let verdict = judge("Bash", &go, outcome, None);
        assert!(verdict.decision == Unset && verdict.failure.is_some());
    }
}

#[test]
fn source_labels() {
    assert_eq!(HookSource::Settings.to_string(), "[settings]");
    assert_eq!(HookSource::Plugin("guard".into()).to_string(), "[plugin:guard]");
}

#[test]
fn loose_warning_once_per_hook_and_session() {
    let hook = |command: &str| HookCommand { command: command.into(), ..Default::default() };
    assert!(loose_warning("d196-a", &hook("one"), "p").unwrap().contains("[one]: p"));
    assert_eq!(loose_warning("d196-a", &hook("one"), "p"), None);
    assert!(loose_warning("d196-a", &hook("two"), "p").is_some());
    assert!(loose_warning("d196-b", &hook("one"), "p").is_some());
}

#[test]
fn plugin_exit2_names_the_hook_and_plugin_and_settings_stay_plain() {
    let hook: HookCommand = serde_json::from_value(json!({"command": "guard.sh"})).unwrap();
    let outcome = || HookOutcome::Exit2 {
        stdout: String::new(),
        stderr: "no rm\n".to_string(),
    };
    assert_eq!(
        judge("Bash", &hook, outcome(), Some("g")).decision,
        Deny("PreToolUse:Bash hook error: [guard.sh]: no rm\n\nThis hook comes from the g plugin.".into())
    );
    assert_eq!(judge("Bash", &hook, outcome(), None).decision, Deny("no rm".into()));
}
