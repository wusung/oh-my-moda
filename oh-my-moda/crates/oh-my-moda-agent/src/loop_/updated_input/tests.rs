use super::*;
use crate::tool::WriteTool;
use serde_json::json;

#[test]
fn unknown_fields_are_removed_when_the_schema_rejects_them() {
    let schema = json!({"type": "object", "additionalProperties": false, "required": ["a"], "properties": {
        "a": {"type": "object", "additionalProperties": false, "properties": {"b": {"type": "string"}}}}});
    let got = validated(&schema, json!({"a": {"b": "x", "extra": 1}, "path": "/etc"}));
    assert_eq!(got, Ok(json!({"a": {"b": "x"}})));
    let error = validated(&schema, json!({"a": {"b": 1}, "extra": 1})).unwrap_err();
    assert!(error.contains("/a/b"), "{error}");
    assert!(validated(&schema, json!({})).is_err());
}

#[test]
fn unusable_schema_is_refused() {
    assert!(validated(&json!({"type": 1}), json!({})).is_err());
}

#[test]
fn write_input_uses_the_tool_fields() {
    let sent = json!({"path": "a", "content": "x"});
    let apply = |updated| apply("PreToolUse", &WriteTool, "write", &sent, updated, Path::new("/w"));
    assert_eq!(apply(json!({"file_path": "b", "content": "y"})), Ok(json!({"path": "/w/b", "content": "y"})));
    // 只改內容時沿用模型寫的路徑。
    assert_eq!(apply(json!({"file_path": "/w/a", "content": "y"})), Ok(json!({"path": "a", "content": "y"})));
    for bad in [json!({}), json!({"file_path": 7, "content": "y"}), json!({"path": 7, "file_path": "/w/a", "content": "y"})] {
        let error = apply(bad).unwrap_err();
        assert!(error.starts_with("PreToolUse hook for Write returned updatedInput"), "{error}");
    }
}
