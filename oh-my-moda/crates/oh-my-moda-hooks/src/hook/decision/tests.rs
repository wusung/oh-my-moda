use std::collections::BTreeMap;

use super::*;
use PreToolUseDecision::{Allow, Ask, Defer, Deny, Unset};
use oh_my_moda_config::settings::{HookCommand, HttpHookFields, HookOnFailure};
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

/// D-202 第 2 部分：每種決策、exit 2 與其他結束碼都保留 `additionalContext`。
#[test]
fn additional_context_is_kept_with_every_decision() {
    let hook = |on_failure| HookCommand { command: "x".into(), on_failure, ..Default::default() };
    let (go, block) = (hook(HookOnFailure::Continue), hook(HookOnFailure::Block));
    let mut outputs: Vec<String> = ["allow", "ask", "defer", "deny"]
        .map(|d| specific(json!({"permissionDecision": d, "additionalContext": "CTXA"})))
        .to_vec();
    let only = specific(json!({"additionalContext": "CTXA"}));
    let mut top: Value = serde_json::from_str(&only).unwrap();
    top["decision"] = json!("block");
    outputs.extend([only.clone(), top.to_string()]);
    for stdout in outputs {
        let context = |hook, outcome| judge("Bash", hook, outcome, None).context;
        let (stderr, want) = (String::new(), Some("CTXA".to_string()));
        assert_eq!(context(&go, HookOutcome::Success { stdout: stdout.clone() }), want, "{stdout}");
        assert_eq!(context(&go, HookOutcome::Exit2 { stdout: stdout.clone(), stderr: stderr.clone() }), want, "{stdout}");
        for hook in [&go, &block] {
            let outcome = HookOutcome::Exited { code: Some(1), stdout: stdout.clone(), stderr: stderr.clone() };
            assert_eq!(context(hook, outcome), want, "{stdout}");
        }
        assert_eq!(context(&go, HookOutcome::Exited { code: None, stdout: stdout.clone(), stderr }), None, "{stdout}");
    }
    // 只有內容時沒有決策，也不算失敗。
    let verdict = judge("Bash", &go, HookOutcome::Exited { code: Some(1), stdout: only, stderr: String::new() }, None);
    assert_eq!((verdict.decision, verdict.failure), (Unset, None));
}

#[test]
fn invalid_additional_context() {
    for output in [
        r#"{"hookSpecificOutput":{"additionalContext":"C"}}"#,
        r#"{"hookSpecificOutput":{"hookEventName":"Stop","additionalContext":"C"}}"#,
        r#"{"additionalContext":"C"}"#,
        r#"log {"hookSpecificOutput":{"hookEventName":"PreToolUse","additionalContext":"C"}}"#,
    ] {
        assert_eq!(parse(output).unwrap().context, None, "{output}");
    }
    assert!(parse(&specific(json!({"additionalContext": 1}))).is_err());
    assert!(parse(&specific(json!({"permissionDecision": "ask", "additionalContext": 1}))).is_err());
    let deny = parse(&specific(json!({"permissionDecision": "deny", "additionalContext": 1}))).unwrap();
    assert!(matches!(deny.decision, Deny(_)) && deny.context.is_none());
}

#[test]
fn system_message_is_kept_for_every_exit_code_but_is_not_a_decision() {
    let hook = |on_failure| HookCommand { command: "x".into(), on_failure, ..Default::default() };
    let (go, block) = (hook(HookOnFailure::Continue), hook(HookOnFailure::Block));
    let stdout = r#"{"systemMessage":"M"}"#.to_string();
    let exited = |code| HookOutcome::Exited { code, stdout: stdout.clone(), stderr: String::new() };
    let message = |hook, outcome| judge("Bash", hook, outcome, None).system_message;
    assert_eq!(message(&go, HookOutcome::Success { stdout: stdout.clone() }).as_deref(), Some("M"));
    assert_eq!(message(&go, HookOutcome::Exit2 { stdout: stdout.clone(), stderr: String::new() }).as_deref(), Some("M"));
    assert_eq!(message(&go, exited(Some(1))).as_deref(), Some("M"));
    assert_eq!(message(&go, exited(None)), None);
    // 仍算失敗：`onFailure: "block"` 照樣擋下。
    assert!(judge("Bash", &go, exited(Some(1)), None).failure.is_some());
    let blocked = judge("Bash", &block, exited(Some(1)), None);
    assert!(matches!(blocked.decision, Deny(_)) && blocked.system_message.as_deref() == Some("M"));
}

/// loose_warning 以 HookCommand 相等比對：網址相同、標頭值不同的兩個
/// hook 是不同的鍵；同一 hook 第二次不是；換會話又是第一次。
#[test]
fn loose_warning_keeps_distinct_hooks() {
    let hook = |value: &str| HookCommand {
        http: HttpHookFields {
            url: "http://127.0.0.1:9/hook".to_string(),
            headers: BTreeMap::from([("X-D339-Header".to_string(), value.to_string())]),
            allowed_env_vars: Vec::new(),
        },
        ..Default::default()
    };
    assert!(loose_warning("d339-dec-s1", &hook("one"), "p").is_some());
    assert_eq!(loose_warning("d339-dec-s1", &hook("one"), "p"), None);
    assert!(loose_warning("d339-dec-s1", &hook("two"), "p").is_some());
    assert!(loose_warning("d339-dec-s2", &hook("one"), "p").is_some());
}

/// 型別錯誤時輸出無效，但有效的 deny 仍然擋下。
#[test]
fn invalid_system_message() {
    assert_eq!(parse(r#"{"systemMessage":"  "}"#).unwrap().system_message, None);
    assert!(parse(r#"{"systemMessage":42}"#).unwrap_err().contains("systemMessage"));
    assert!(parse(r#"{"systemMessage":42,"decision":"approve"}"#).is_err());
    let mut nested: Value = serde_json::from_str(&specific(json!({"permissionDecision": "deny"}))).unwrap();
    nested["systemMessage"] = json!(42);
    for output in [nested.to_string(), r#"{"systemMessage":42,"decision":"block"}"#.to_string()] {
        let verdict = parse(&output).unwrap();
        assert!(matches!(verdict.decision, Deny(_)) && verdict.system_message.is_none(), "{output}");
    }
}
