use crate::chat_completions::config::{ChatConfig, MaxTokensField};
use crate::chat_completions::headers::ExtraHeaders;
use super::build_request;
use serde_json::json;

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
        {"role":"assistant","content":"done"}]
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
            {"role":"assistant","content":"done"}]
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
