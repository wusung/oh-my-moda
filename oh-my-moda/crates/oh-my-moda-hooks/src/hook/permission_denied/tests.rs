use super::{retry_field, specific_bool};
use serde_json::{json, Value};

#[test]
fn retry_field_from_hook_specific_output() {
    let stdout = r#"{"hookSpecificOutput":{"retry":true}}"#;
    assert_eq!(retry_field(stdout), Some(true));
}

#[test]
fn retry_field_from_top_level() {
    let stdout = r#"{"retry":true}"#;
    assert_eq!(retry_field(stdout), Some(true));
}

#[test]
fn retry_field_false() {
    let stdout = r#"{"hookSpecificOutput":{"retry":false}}"#;
    assert_eq!(retry_field(stdout), Some(false));
}

#[test]
fn retry_field_none_for_non_object() {
    assert_eq!(retry_field("not json"), None);
    assert_eq!(retry_field("[]"), None);
    assert_eq!(retry_field("42"), None);
}

#[test]
fn retry_field_none_for_missing_retry() {
    let stdout = r#"{"hookSpecificOutput":{"other":1}}"#;
    assert_eq!(retry_field(stdout), None);
}

#[test]
fn specific_bool_extracts_bool() {
    let mut fields = serde_json::Map::new();
    fields.insert("retry".to_string(), Value::Bool(true));
    assert_eq!(specific_bool(&fields, "retry"), Some(true));
}

#[test]
fn specific_bool_returns_none_for_missing() {
    let fields = serde_json::Map::new();
    assert_eq!(specific_bool(&fields, "retry"), None);
}

#[test]
fn specific_bool_returns_none_for_wrong_type() {
    let mut fields = serde_json::Map::new();
    fields.insert("retry".to_string(), Value::String("yes".to_string()));
    assert_eq!(specific_bool(&fields, "retry"), None);
}
