use super::*;

#[test]
fn add_without_recording_is_empty() {
    let d = Denials::default();
    assert!(!d.is_recording());
    d.add(Source::Gate, &tool_call("bash"));
    assert!(d.list().is_empty());
}

#[test]
fn recording_collects_one() {
    let d = Denials::recording();
    assert!(d.is_recording());
    d.add(Source::Hook, &tool_call("bash"));
    let list = d.list();
    assert_eq!(list.len(), 1);
    assert_eq!(list[0]["tool_name"], "bash");
    assert_eq!(list[0]["decision_reason_type"], "hook");
}

#[test]
fn clones_share_content() {
    let a = Denials::recording();
    let b = a.clone();
    a.add(Source::Gate, &tool_call("write"));
    assert_eq!(b.list().len(), 1);
}

#[test]
fn tool_input_object_passthrough() {
    let d = Denials::recording();
    d.add(Source::Gate, &tool_call_args(serde_json::json!({"command": "ls"})));
    assert_eq!(d.list()[0]["tool_input"], serde_json::json!({"command": "ls"}));
}

#[test]
fn tool_input_string_parsed() {
    let d = Denials::recording();
    d.add(Source::Gate, &tool_call_args(serde_json::json!("{\"command\": \"ls\"}")));
    assert_eq!(d.list()[0]["tool_input"], serde_json::json!({"command": "ls"}));
}

#[test]
fn tool_input_other_becomes_empty_object() {
    let d = Denials::recording();
    d.add(Source::Gate, &tool_call_args(serde_json::json!(42)));
    assert_eq!(d.list()[0]["tool_input"], serde_json::json!({}));
}

#[test]
fn tool_input_invalid_json_string_becomes_empty_object() {
    let d = Denials::recording();
    d.add(Source::Gate, &tool_call_args(serde_json::json!("not json")));
    assert_eq!(d.list()[0]["tool_input"], serde_json::json!({}));
}

#[test]
fn tool_input_non_object_json_string_becomes_empty_object() {
    let d = Denials::recording();
    d.add(Source::Gate, &tool_call_args(serde_json::json!("42")));
    assert_eq!(d.list()[0]["tool_input"], serde_json::json!({}));
}

#[test]
fn all_source_strings() {
    assert_eq!(Source::Gate.as_str(), "permission_gate");
    assert_eq!(Source::Hook.as_str(), "hook");
    assert_eq!(Source::User.as_str(), "user_prompt");
    assert_eq!(Source::Default.as_str(), "default_deny");
}

fn tool_call(name: &str) -> oh_my_moda_model::traits::ToolCall {
    oh_my_moda_model::traits::ToolCall {
        id: "call_1".to_string(),
        name: name.to_string(),
        args: serde_json::json!({}),
    }
}

fn tool_call_args(args: serde_json::Value) -> oh_my_moda_model::traits::ToolCall {
    oh_my_moda_model::traits::ToolCall {
        id: "call_1".to_string(),
        name: "bash".to_string(),
        args,
    }
}
