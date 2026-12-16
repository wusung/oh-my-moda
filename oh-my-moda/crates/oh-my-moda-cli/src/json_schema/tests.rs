use super::*;

#[test]
fn string_schema_accepts_plain_text() {
    let schema: Value = serde_json::from_str(r#"{"type": "string"}"#).unwrap();
    let compiled = jsonschema::Validator::new(&schema).unwrap();
    let value = input_value("test");
    assert!(validate_json_schema(&compiled, &value).is_empty());
}

#[test]
fn object_schema_rejects_plain_text() {
    let schema: Value = serde_json::from_str(r#"{"type": "object"}"#).unwrap();
    let compiled = jsonschema::Validator::new(&schema).unwrap();
    let value = input_value("test");
    assert!(!validate_json_schema(&compiled, &value).is_empty());
}

#[test]
fn required_field_missing() {
    let schema: Value =
        serde_json::from_str(r#"{"type": "object", "required": ["msg"]}"#).unwrap();
    let compiled = jsonschema::Validator::new(&schema).unwrap();
    let value: Value = serde_json::from_str(r#"{}"#).unwrap();
    assert!(!validate_json_schema(&compiled, &value).is_empty());
}

#[test]
fn type_mismatch() {
    let schema: Value =
        serde_json::from_str(r#"{"type": "object", "properties": {"n": {"type": "integer"}}}"#)
            .unwrap();
    let compiled = jsonschema::Validator::new(&schema).unwrap();
    let value: Value = serde_json::from_str(r#"{"n": "not-a-number"}"#).unwrap();
    assert!(!validate_json_schema(&compiled, &value).is_empty());
}

/// 驗收 schema 形狀：純文字提示包成 {"prompt": <文字>} 後，字串型 prompt 欄位應通過（AC-019-01）。
#[test]
fn object_schema_accepts_wrapped_prompt_text() {
    let schema: Value = serde_json::from_str(
        r#"{"type":"object","properties":{"prompt":{"type":"string"}},"required":["prompt"]}"#,
    )
    .unwrap();
    let compiled = jsonschema::Validator::new(&schema).unwrap();
    assert!(validate_json_schema(&compiled, &prompt_value("test")).is_empty());
}

/// 驗收 schema 形狀：prompt 欄位定義為 integer 時，純文字提示應被拒絕（AC-019-02）。
#[test]
fn integer_prompt_schema_rejects_text() {
    let schema: Value = serde_json::from_str(
        r#"{"type":"object","properties":{"prompt":{"type":"integer"}},"required":["prompt"]}"#,
    )
    .unwrap();
    let compiled = jsonschema::Validator::new(&schema).unwrap();
    assert!(!validate_json_schema(&compiled, &prompt_value("test")).is_empty());
}

#[test]
fn prompt_value_wraps_text_under_prompt_key() {
    assert_eq!(prompt_value("test"), serde_json::json!({"prompt": "test"}));
}
