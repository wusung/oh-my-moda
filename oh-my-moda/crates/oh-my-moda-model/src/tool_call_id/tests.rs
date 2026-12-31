//! SA-365 3c：工具呼叫 id 可攜式。

use super::{make_portable, sanitize_id};
use serde_json::{json, Value};

fn msg(role: &str, content: Value) -> Value {
    json!({"role": role, "content": content})
}

#[test]
fn tool_use_and_tool_result_are_sanitized_together() {
    let mut messages: Vec<Value> = vec![
        msg("user", json!("hi")),
        msg("assistant", json!([
            {"type": "tool_use", "id": "functions.Read:0", "name": "Read", "input": {}}
        ])),
        msg("user", json!([
            {"type": "tool_result", "tool_use_id": "functions.Read:0", "content": "boom"}
        ])),
    ];
    make_portable(&mut messages);
    let assistant = &messages[1]["content"][0];
    let result = &messages[2]["content"][0];
    assert_eq!(assistant["id"], "functions_x2e_Read_x3a_0");
    assert_eq!(result["tool_use_id"], "functions_x2e_Read_x3a_0");
    assert_eq!(assistant["id"], result["tool_use_id"]);
}

#[test]
fn plain_id_is_unchanged() {
    let mut messages: Vec<Value> = vec![
        msg("assistant", json!([
            {"type": "tool_use", "id": "toolu_01-A", "name": "Read", "input": {}}
        ])),
        msg("user", json!([
            {"type": "tool_result", "tool_use_id": "toolu_01-A", "content": "ok"}
        ])),
    ];
    make_portable(&mut messages);
    assert_eq!(messages[0]["content"][0]["id"], "toolu_01-A");
    assert_eq!(messages[1]["content"][0]["tool_use_id"], "toolu_01-A");
}

#[test]
fn text_blocks_and_string_content_are_unchanged() {
    let mut messages: Vec<Value> = vec![
        msg("user", json!("plain text")),
        msg("assistant", json!("just text")),
        msg("user", json!([
            {"type": "text", "text": "a"}
        ])),
    ];
    make_portable(&mut messages);
    assert_eq!(messages[0]["content"], "plain text");
    assert_eq!(messages[1]["content"], "just text");
    assert_eq!(messages[2]["content"][0]["text"], "a");
}

#[test]
fn different_raw_ids_stay_different() {
    let mut a: Vec<Value> = vec![msg("assistant", json!([
        {"type": "tool_use", "id": "a.b", "name": "n", "input": {}}
    ]))];
    let mut b: Vec<Value> = vec![msg("assistant", json!([
        {"type": "tool_use", "id": "a:b", "name": "n", "input": {}}
    ]))];
    make_portable(&mut a);
    make_portable(&mut b);
    assert_ne!(a[0]["content"][0]["id"], b[0]["content"][0]["id"]);
    assert_eq!(a[0]["content"][0]["id"], "a_x2e_b");
    assert_eq!(b[0]["content"][0]["id"], "a_x3a_b");
}

#[test]
fn sanitize_id_example() {
    assert_eq!(sanitize_id("functions.Read:0"), "functions_x2e_Read_x3a_0");
}
