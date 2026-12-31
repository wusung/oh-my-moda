use crate::chat_completions::config::{ChatConfig, MaxTokensField};
use crate::chat_completions::headers::ExtraHeaders;
use crate::chat_completions::protocol::Protocol;
use super::build_request;
use serde_json::{json, Value};

fn base_config() -> ChatConfig {
    ChatConfig {
        provider_id: "acme".into(),
        base_url: "https://example.com/v1".into(),
        model: "m1".into(),
        version: "0.12.0".into(),
        headers: ExtraHeaders::new(),
        max_tokens_field: MaxTokensField::default(),
        limit_output: None,
        limit_context: None,
        effort: None,
        effort_levels: Vec::new(),
        key_source: None,
        protocol: Protocol::default(),
        reasoning_summary: false,
    }
}

#[test]
fn full_history_request_json_matches_expected() {
    let cfg = base_config();
    let prompt = json!([
        {"role":"system","content":"S"},
        {"role":"user","content":"a"},
        {"role":"user","content":"b"},
        {"role":"assistant","content":"","thinking_blocks":[{"type":"thinking","thinking":"T","signature":"SIG"}],
         "tool_calls":[{"id":"functions.Read:0","type":"function","function":{"name":"Read","arguments":"{\"p\":1}"}},
                       {"id":"functions_Read_0","type":"function","function":{"name":"Read","arguments":""}}]},
        {"role":"tool","tool_call_id":"functions.Read:0","content":"boom","is_error":true},
        {"role":"tool","tool_call_id":"functions_Read_0","content":"ok"},
        {"role":"assistant","content":"look",
         "tool_calls":[{"id":"functions.Write:1","type":"function","function":{"name":"Write","arguments":"{}"}}]},
        {"role":"tool","tool_call_id":"functions.Write:1","content":"wrote"}]
    ).to_string();
    let req = build_request(&cfg, &prompt, None);
    let expected = json!({
        "model": "m1",
        "stream": true,
        "stream_options": {"include_usage": true},
        "messages": [
            {"role":"system","content":"S"},
            {"role":"user","content":"a\n\nb"},
            {"role":"assistant","content":null,
             "tool_calls":[{"id":"functions_x2e_Read_x3a_0","type":"function","function":{"name":"Read","arguments":"{\"p\":1}"}},
                           {"id":"functions_Read_0","type":"function","function":{"name":"Read","arguments":"{}"}}]},
            {"role":"tool","tool_call_id":"functions_x2e_Read_x3a_0","content":"Error: boom"},
            {"role":"tool","tool_call_id":"functions_Read_0","content":"ok"},
            {"role":"assistant","content":"look",
             "tool_calls":[{"id":"functions_x2e_Write_x3a_1","type":"function","function":{"name":"Write","arguments":"{}"}}]},
            {"role":"tool","tool_call_id":"functions_x2e_Write_x3a_1","content":"wrote"}]
    });
    assert_eq!(req, expected);

    // 確保沒有送出應移除的欄位
    let obj = req.as_object().unwrap();
    assert!(!obj.contains_key("tool_choice"));
    assert!(!obj.contains_key("thinking"));
    assert!(!obj.contains_key("cache_control"));
    for m in req["messages"].as_array().unwrap() {
        let mo = m.as_object().unwrap();
        assert!(!mo.contains_key("thinking_blocks"));
        assert!(!mo.contains_key("is_error"));
    }
}

#[test]
fn plain_text_prompt_becomes_single_user_message() {
    let cfg = base_config();
    let req = build_request(&cfg, "hello world", None);
    assert_eq!(
        req,
        json!({
            "model": "m1",
            "stream": true,
            "stream_options": {"include_usage": true},
            "messages": [{"role": "user", "content": "hello world"}]
        })
    );
}

#[test]
fn empty_array_becomes_single_user_message() {
    let cfg = base_config();
    let req = build_request(&cfg, "[]", None);
    assert_eq!(
        req["messages"],
        json!([{"role": "user", "content": "[]"}])
    );
}

#[test]
fn user_text_blocks_joined_into_string() {
    let cfg = base_config();
    let prompt = json!([
        {"role": "user", "content": [
            {"type": "text", "text": "a"},
            {"type": "text", "text": "b"}
        ]}
    ]).to_string();
    let req = build_request(&cfg, &prompt, None);
    assert_eq!(req["messages"][0]["content"], "a\n\nb");
}

#[test]
fn user_content_with_image_kept_as_array() {
    let cfg = base_config();
    let prompt = json!([
        {"role": "user", "content": [
            {"type": "image_url", "image_url": {"url": "data:image/png;base64,abc"}}
        ]}
    ]).to_string();
    let req = build_request(&cfg, &prompt, None);
    assert_eq!(
        req["messages"][0]["content"],
        json!([{"type": "image_url", "image_url": {"url": "data:image/png;base64,abc"}}])
    );
}

#[test]
fn tool_def_function_format_passthrough_without_cache_control() {
    let cfg = base_config();
    let tools = vec![json!({
        "type": "function",
        "function": {
            "name": "t",
            "description": "d",
            "parameters": {"type": "object"},
            "cache_control": {"type": "ephemeral"}
        }
    })];
    let req = build_request(&cfg, "hi", Some(&tools));
    assert_eq!(
        req["tools"][0],
        json!({
            "type": "function",
            "function": {"name": "t", "description": "d", "parameters": {"type": "object"}}
        })
    );
}

#[test]
fn tool_def_input_schema_converted_to_parameters() {
    let cfg = base_config();
    let tools = vec![json!({
        "name": "t",
        "description": "d",
        "input_schema": {"type": "object", "properties": {}}
    })];
    let req = build_request(&cfg, "hi", Some(&tools));
    assert_eq!(
        req["tools"][0],
        json!({
            "type": "function",
            "function": {
                "name": "t",
                "description": "d",
                "parameters": {"type": "object", "properties": {}}
            }
        })
    );
}

#[test]
fn no_tools_when_empty() {
    let cfg = base_config();
    let req = build_request(&cfg, "hi", Some(&[]));
    assert!(!req.as_object().unwrap().contains_key("tools"));
}

#[test]
fn output_limit_not_sent_by_default() {
    let cfg = base_config();
    let req = build_request(&cfg, "hi", None);
    assert!(!req.as_object().unwrap().contains_key("max_tokens"));
    assert!(!req.as_object().unwrap().contains_key("max_completion_tokens"));
}

#[test]
fn limit_output_with_both_field_names() {
    let mut cfg = base_config();
    cfg.limit_output = Some(100);
    let req = build_request(&cfg, "hi", None);
    assert_eq!(req["max_tokens"], 100);
    assert!(!req.as_object().unwrap().contains_key("max_completion_tokens"));

    let mut cfg = base_config();
    cfg.max_tokens_field = MaxTokensField::MaxCompletionTokens;
    cfg.limit_output = Some(100);
    let req = build_request(&cfg, "hi", None);
    assert_eq!(req["max_completion_tokens"], 100);
    assert!(!req.as_object().unwrap().contains_key("max_tokens"));
}

#[test]
fn effort_in_and_not_in_levels() {
    let mut cfg = base_config();
    cfg.effort = Some("high".into());
    cfg.effort_levels = vec!["low".into(), "high".into()];
    let req = build_request(&cfg, "hi", None);
    assert_eq!(req["reasoning_effort"], "high");

    let mut cfg = base_config();
    cfg.effort = Some("high".into());
    cfg.effort_levels = vec!["low".into()];
    let req = build_request(&cfg, "hi", None);
    assert!(!req.as_object().unwrap().contains_key("reasoning_effort"));
}

#[test]
fn assistant_no_text_no_tools_content_empty_string() {
    let cfg = base_config();
    let prompt = json!([{"role": "assistant", "content": ""}]).to_string();
    let req = build_request(&cfg, &prompt, None);
    assert_eq!(req["messages"][0]["content"], "");
}

#[test]
fn assistant_with_tool_calls_content_null() {
    let cfg = base_config();
    let prompt = json!([{
        "role": "assistant",
        "content": "",
        "tool_calls": [{"id": "c1", "type": "function", "function": {"name": "t", "arguments": "{}"}}]
    }])
    .to_string();
    let req = build_request(&cfg, &prompt, None);
    assert_eq!(req["messages"][0]["content"], Value::Null);
    assert!(req["messages"][0].as_object().unwrap().contains_key("tool_calls"));
}

#[test]
fn tool_arguments_null_string_and_empty_become_empty_object() {
    // tool_arguments 是內部函式，透過 build_request 驗證。
    let cfg = base_config();
    let prompt = json!([{
        "role": "assistant",
        "content": "",
        "tool_calls": [
            {"id": "c1", "type": "function", "function": {"name": "t1", "arguments": "null"}},
            {"id": "c2", "type": "function", "function": {"name": "t2", "arguments": ""}},
            {"id": "c3", "type": "function", "function": {"name": "t3", "arguments": "  "}},
        ]
    }])
    .to_string();
    let req = build_request(&cfg, &prompt, None);
    let calls = req["messages"][0]["tool_calls"].as_array().unwrap();
    for call in calls {
        assert_eq!(call["function"]["arguments"], "{}");
    }
}

#[test]
fn is_error_content_already_prefixed_not_doubled() {
    let cfg = base_config();
    let prompt = json!([{
        "role": "tool",
        "tool_call_id": "c1",
        "content": "Error: boom",
        "is_error": true
    }])
    .to_string();
    let req = build_request(&cfg, &prompt, None);
    assert_eq!(req["messages"][0]["content"], "Error: boom");
    assert!(!req["messages"][0].as_object().unwrap().contains_key("is_error"));
}

#[test]
fn tool_def_without_description_omits_key() {
    let cfg = base_config();
    let tools = vec![json!({
        "name": "t",
        "input_schema": {"type": "object"}
    })];
    let req = build_request(&cfg, "hi", Some(&tools));
    let f = &req["tools"][0]["function"];
    assert!(!f.as_object().unwrap().contains_key("description"));
    assert_eq!(f["name"], "t");
}

#[test]
fn adjacent_user_one_with_image_merges_to_array() {
    let cfg = base_config();
    let prompt = json!([
        {"role": "user", "content": "a"},
        {"role": "user", "content": [{"type": "image_url", "image_url": {"url": "x"}}]}
    ])
    .to_string();
    let req = build_request(&cfg, &prompt, None);
    assert_eq!(
        req["messages"][0]["content"],
        json!([
            {"type": "text", "text": "a"},
            {"type": "image_url", "image_url": {"url": "x"}}
        ])
    );
}
