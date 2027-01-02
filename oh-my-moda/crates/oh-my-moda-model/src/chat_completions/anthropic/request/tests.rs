use super::build_request;
use serde_json::{Value, json};

const ORIGIN: &str = "p/m";

fn build(prompt: &Value, bound_from: usize, tools: Option<&[Value]>) -> Value {
    build_request("m", ORIGIN, 1000, bound_from, &prompt.to_string(), tools)
}

#[test]
fn sa370_request_has_only_the_listed_fields() {
    let plain = build(&json!([{"role": "user", "content": "hi"}]), 0, Some(&[]));
    let keys: Vec<&str> = plain.as_object().unwrap().keys().map(String::as_str).collect();
    let mut sorted = keys.clone();
    sorted.sort_unstable();
    assert_eq!(sorted, ["max_tokens", "messages", "model", "stream"]);
    assert_eq!((&plain["max_tokens"], &plain["stream"]), (&json!(1000), &json!(true)));
    let tool = json!({"type": "function", "function": {"name": "f", "parameters": {"type": "object"}}});
    let full = build(&json!([{"role": "system", "content": "s"}, {"role": "user", "content": "hi"}]), 0, Some(&[tool]));
    assert_eq!(full["system"], "s");
    assert_eq!(full["tools"][0]["input_schema"]["type"], "object");
}

#[test]
fn sa370_tool_results_stay_paired_after_id_cleanup() {
    let call = json!({"id": "functions.Read:0", "type": "function", "function": {"name": "Read", "arguments": "{bad"}});
    let out = build(
        &json!([
            {"role": "user", "content": "go"},
            {"role": "assistant", "content": "", "tool_calls": [call]},
            {"role": "tool", "tool_call_id": "functions.Read:0", "content": "no", "is_error": true},
        ]),
        0,
        None,
    );
    let (used, result) = (&out["messages"][1]["content"][0], &out["messages"][2]["content"][0]);
    assert_eq!(used["id"], result["tool_use_id"]);
    assert_eq!(used["id"], "functions_x2e_Read_x3a_0");
    assert_eq!(used["input"]["_raw_arguments"], "{bad");
    assert_eq!(result["is_error"], true);
}

fn with_thinking(blocks: Value) -> Value {
    json!([
        {"role": "user", "content": "q"},
        {"role": "assistant", "content": "a", "thinking_blocks": blocks},
        {"role": "user", "content": "next"},
    ])
}

fn own(origin: &str) -> Value {
    json!([{"type": "provider_items", "origin": origin, "items": [
        {"type": "thinking", "thinking": "t", "signature": "sig"},
        {"type": "redacted_thinking", "data": "d"},
        {"type": "thinking", "thinking": "unsigned", "signature": ""},
        {"type": "text", "text": "not thinking"},
    ]}])
}

fn kinds(request: &Value) -> Vec<String> {
    let content = request["messages"][1]["content"].as_array().unwrap();
    content.iter().map(|b| b["type"].as_str().unwrap().to_string()).collect()
}

#[test]
fn sa370_only_own_signed_thinking_is_replayed_and_goes_first() {
    let kept = build(&with_thinking(own(ORIGIN)), 1, None);
    assert_eq!(kinds(&kept), ["thinking", "redacted_thinking", "text"]);
    assert_eq!(kept["messages"][1]["content"][0]["signature"], "sig");
    assert_eq!(kinds(&build(&with_thinking(own("other/m")), 0, None)), ["text"]);
    assert_eq!(kinds(&build(&with_thinking(own(ORIGIN)), 2, None)), ["text"]);
    let general = json!([{"type": "thinking", "thinking": "t", "signature": "sig"}]);
    assert_eq!(kinds(&build(&with_thinking(general), 0, None)), ["text"]);
}
