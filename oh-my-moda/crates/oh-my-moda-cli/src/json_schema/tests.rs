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
