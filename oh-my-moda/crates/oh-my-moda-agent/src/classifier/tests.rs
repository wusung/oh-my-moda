use super::*;
use serde_json::{json, Value};

#[test]
fn classify_text_allow_only() {
    assert_eq!(classify_text("allow"), Some(true));
    assert_eq!(classify_text("ALLOW"), Some(true));
    assert_eq!(classify_text("The action is allow."), Some(true));
}

#[test]
fn classify_text_deny_only() {
    assert_eq!(classify_text("deny"), Some(false));
}

#[test]
fn classify_text_ambiguous_is_none() {
    assert_eq!(classify_text("maybe"), None);
    assert_eq!(classify_text("allow and deny"), None);
    assert_eq!(classify_text(""), None);
}

#[test]
fn summarize_args_object_keys_only() {
    let args = serde_json::json!({"path": "/tmp/x", "secret": "hunter2"});
    assert_eq!(summarize_args(&args), "{path,secret}");
}

#[test]
fn summarize_args_string_truncates() {
    let long = "a".repeat(200);
    let args = Value::String(long.clone());
    let s = summarize_args(&args);
    assert!(s.len() <= 90, "summary should be truncated, got {s}");
    assert!(!s.contains(&long[90..]));
}
