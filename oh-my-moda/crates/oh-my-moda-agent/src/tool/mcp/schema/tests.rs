use super::flatten::{
    adapt, ALL_OF_PREFIX, ANY_OF_PREFIX, NON_OBJECT_BRANCH_PREFIX, ONE_OF_PREFIX,
};
use serde_json::{json, Value};

fn def(schema: Value) -> serde_json::Value {
    json!({"name": "t", "inputSchema": schema})
}

#[test]
fn any_of_is_flattened_with_intersected_required() {
    let mut d = def(json!({
        "type": "object",
        "anyOf": [
            {"properties": {"a": {"type": "string"}}, "required": ["a"]},
            {"properties": {"b": {"type": "integer"}}, "required": ["b"]},
        ]
    }));
    assert!(adapt(&mut d).is_ok(), "{}", d);
    let s = &d["inputSchema"];
    assert!(!s.as_object().unwrap().contains_key("anyOf"));
    let props = s["properties"].as_object().unwrap();
    assert_eq!(props.len(), 2);
    assert_eq!(props["a"], json!({"type": "string"}));
    assert_eq!(props["b"], json!({"type": "integer"}));
    assert_eq!(s["required"], json!([]));
    assert_eq!(s["description"], ANY_OF_PREFIX);
    assert_eq!(s["additionalProperties"], true);
}

#[test]
fn one_of_uses_exactly_one_prefix() {
    let mut d = def(json!({
        "type": "object",
        "oneOf": [
            {"properties": {"a": {"type": "string"}}},
            {"properties": {"b": {"type": "integer"}}},
        ]
    }));
    assert!(adapt(&mut d).is_ok());
    assert_eq!(d["inputSchema"]["description"], ONE_OF_PREFIX);
    assert_eq!(d["inputSchema"]["required"], json!([]));
}

#[test]
fn all_of_union_properties_and_required() {
    let mut d = def(json!({
        "type": "object",
        "required": ["root"],
        "allOf": [
            {"properties": {"a": {"type": "string"}}, "required": ["a"]},
            {"properties": {"b": {"type": "string"}}, "required": ["a", "b"]},
        ]
    }));
    assert!(adapt(&mut d).is_ok());
    let s = &d["inputSchema"];
    assert!(!s.as_object().unwrap().contains_key("allOf"));
    assert_eq!(s["properties"].as_object().unwrap().len(), 2);
    assert_eq!(s["required"], json!(["root", "a", "b"]));
    assert_eq!(s["description"], ALL_OF_PREFIX);
}

#[test]
fn same_name_different_type_becomes_any_of() {
    let mut d = def(json!({
        "type": "object",
        "anyOf": [
            {"properties": {"k": {"type": "string"}}},
            {"properties": {"k": {"type": "integer"}}},
        ]
    }));
    assert!(adapt(&mut d).is_ok());
    assert_eq!(
        d["inputSchema"]["properties"]["k"],
        json!({"anyOf": [{"type": "string"}, {"type": "integer"}]})
    );
}

#[test]
fn local_dollar_ref_is_resolved_and_defs_kept() {
    let mut d = def(json!({
        "type": "object",
        "anyOf": [{"$ref": "#/$defs/Addr"}],
        "$defs": {
            "Addr": {"type": "object", "properties": {"a": {"type": "string"}}, "required": ["a"]}
        }
    }));
    assert!(adapt(&mut d).is_ok(), "{}", d);
    let s = &d["inputSchema"];
    assert!(!s.as_object().unwrap().contains_key("anyOf"));
    assert_eq!(s["properties"]["a"], json!({"type": "string"}));
    assert_eq!(s["required"], json!(["a"]));
    assert!(s.get("$defs").is_some());
}

#[test]
fn non_object_branch_uses_empty_properties_and_group_prefix() {
    let mut d = def(json!({
        "type": "object",
        "anyOf": [
            {"type": "string"},
            {"properties": {"a": {"type": "string"}}, "required": ["a"]},
        ]
    }));
    assert!(adapt(&mut d).is_ok());
    assert_eq!(d["inputSchema"]["description"], NON_OBJECT_BRANCH_PREFIX);
    assert_eq!(d["inputSchema"]["required"], json!(["a"]));
}

#[test]
fn both_branches_require_a_gives_a() {
    let mut d = def(json!({
        "type": "object",
        "anyOf": [
            {"properties": {"a": {"type": "string"}}, "required": ["a"]},
            {"properties": {"b": {"type": "string"}}, "required": ["a"]},
        ]
    }));
    assert!(adapt(&mut d).is_ok());
    assert_eq!(d["inputSchema"]["required"], json!(["a"]));
}

#[test]
fn invalid_type_value_is_rejected() {
    let mut d = def(json!({"type": "strin"}));
    let err = adapt(&mut d).unwrap_err();
    assert!(err.contains("meta-schema"), "{err}");
}

#[test]
fn root_type_string_is_rejected() {
    let mut d = def(json!({"type": "string", "properties": {}}));
    assert_eq!(adapt(&mut d).unwrap_err(), "根 type 必須是 object");
}

#[test]
fn non_object_root_is_rejected() {
    let mut d = def(json!(["a", "b"]));
    assert_eq!(adapt(&mut d).unwrap_err(), "根不是 JSON 物件");
}

#[test]
fn bad_property_name_is_rejected() {
    let mut d = def(json!({"type": "object", "properties": {"bad key!": {"type": "string"}}}));
    assert!(adapt(&mut d).is_err());
}

#[test]
fn property_name_length_limit() {
    let mut long = def(json!({
        "type": "object",
        "properties": {"k".repeat(65): {"type": "string"}}
    }));
    assert!(adapt(&mut long).is_err());
    let mut ok = def(json!({
        "type": "object",
        "properties": {"k".repeat(64): {"type": "string"}}
    }));
    assert!(adapt(&mut ok).is_ok());
}

#[test]
fn declared_draft_skips_meta_validation() {
    let mut d = def(json!({
        "type": "strin",
        "$schema": "http://json-schema.org/draft-07/schema#"
    }));
    assert!(adapt(&mut d).is_ok());
    assert_eq!(d["inputSchema"]["type"], "strin");
}

#[test]
fn nested_type_error_is_rejected_by_meta_validation() {
    let mut d = def(json!({
        "type": "object",
        "properties": {"n": {"type": "strin"}}
    }));
    assert!(adapt(&mut d).is_err());
}

#[test]
fn cyclic_dollar_ref_is_rejected() {
    let mut d = def(json!({
        "type": "object",
        "anyOf": [{"$ref": "#/$defs/A"}],
        "$defs": {"A": {"$ref": "#/$defs/A"}}
    }));
    assert!(adapt(&mut d).is_err());
}

#[test]
fn missing_input_schema_gets_default() {
    let mut d = json!({"name": "t"});
    assert!(adapt(&mut d).is_ok());
    assert_eq!(d["inputSchema"], json!({"type": "object", "properties": {}}));
}

#[test]
fn description_prefix_is_prepended() {
    let mut d = def(json!({
        "type": "object",
        "description": "原本的說明",
        "anyOf": [{"properties": {"a": {"type": "string"}}}]
    }));
    assert!(adapt(&mut d).is_ok());
    assert_eq!(
        d["inputSchema"]["description"],
        format!("{ANY_OF_PREFIX}\n\n原本的說明")
    );
}

#[test]
fn inner_any_of_is_left_untouched() {
    let inner = json!({"anyOf": [{"type": "string"}, {"type": "integer"}]});
    let mut d = def(json!({
        "type": "object",
        "properties": {"n": inner.clone()}
    }));
    assert!(adapt(&mut d).is_ok());
    assert_eq!(d["inputSchema"]["properties"]["n"], inner);
    assert!(!d["inputSchema"].as_object().unwrap().contains_key("anyOf"));
}
