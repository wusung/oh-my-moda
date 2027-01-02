use super::{failed, judge, non_empty, object_field, specific_field};
use crate::hook::HookOutcome;

#[test]
fn non_empty_returns_none_for_blank() {
    assert_eq!(non_empty("".to_string()), None);
    assert_eq!(non_empty("   \n  ".to_string()), None);
}

#[test]
fn non_empty_returns_some_for_content() {
    assert_eq!(non_empty("hello".to_string()), Some("hello".to_string()));
}

#[test]
fn specific_field_extracts_string() {
    let mut fields = serde_json::Map::new();
    fields.insert("additionalContext".to_string(), serde_json::Value::String("ctx".to_string()));
    assert_eq!(specific_field(&fields, "additionalContext"), Some("ctx".to_string()));
}

#[test]
fn specific_field_ignores_empty() {
    let mut fields = serde_json::Map::new();
    fields.insert("key".to_string(), serde_json::Value::String("  ".to_string()));
    assert_eq!(specific_field(&fields, "key"), None);
}

#[test]
fn object_field_prefers_hook_specific_output() {
    let stdout = r#"{"hookSpecificOutput":{"additionalContext":"from specific","systemMessage":"in specific"},"systemMessage":"top"}"#;
    assert_eq!(object_field(stdout, "additionalContext"), Some("from specific".to_string()));
    assert_eq!(object_field(stdout, "systemMessage"), Some("in specific".to_string()));
}

#[test]
fn object_field_falls_back_to_top_level() {
    let stdout = r#"{"additionalContext":"from top"}"#;
    assert_eq!(object_field(stdout, "additionalContext"), Some("from top".to_string()));
}

#[test]
fn object_field_returns_none_for_invalid_json() {
    assert_eq!(object_field("not json", "key"), None);
}

#[test]
fn judge_success_returns_context_and_system_message() {
    let outcome = HookOutcome::Success {
        stdout: r#"{"additionalContext":"ctx","systemMessage":"sm"}"#.to_string(),
    };
    let v = judge(outcome);
    assert_eq!(v.context, Some("ctx".to_string()));
    assert_eq!(v.system_message, Some("sm".to_string()));
    assert_eq!(v.failure, None);
    assert_eq!(v.warning, None);
}

#[test]
fn judge_exit_2_is_warning_not_failure() {
    let outcome = HookOutcome::Exit2 {
        stdout: "".to_string(),
        stderr: "err msg".to_string(),
    };
    let v = judge(outcome);
    assert_eq!(v.failure, None);
    assert!(v.warning.is_some());
    assert!(v.warning.unwrap().contains("exited with code 2"));
}

#[test]
fn judge_failed_returns_failure() {
    let outcome = HookOutcome::Failed {
        code: Some(1),
        stderr: "boom".to_string(),
    };
    let v = judge(outcome);
    assert!(v.failure.is_some());
    assert_eq!(v.context, None);
    assert_eq!(v.system_message, None);
}

#[test]
fn judge_timed_out_returns_failure() {
    let outcome = HookOutcome::TimedOut(std::time::Duration::from_secs(30));
    let v = judge(outcome);
    assert!(v.failure.is_some());
}

#[test]
fn failed_creates_failure_verdict() {
    let v = failed(Some(2), "stderr text".to_string());
    assert!(v.failure.is_some());
    assert!(v.context.is_none());
    assert_eq!(v.system_message, None);
}
