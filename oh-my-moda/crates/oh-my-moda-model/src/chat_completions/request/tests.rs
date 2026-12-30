use super::*;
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
fn no_output_limit_when_not_set() {
    let cfg = base_config();
    let req = build_request(&cfg, &[json!({"role": "user", "content": "hi"})], None);
    assert!(!req.as_object().unwrap().contains_key("max_tokens"));
    assert!(!req.as_object().unwrap().contains_key("max_completion_tokens"));
    assert_eq!(req["stream"], true);
    assert_eq!(req["stream_options"]["include_usage"], true);
}

#[test]
fn limit_output_sent_with_configured_field_name() {
    let mut cfg = base_config();
    cfg.limit_output = Some(100);
    let req = build_request(&cfg, &[json!({"role": "user", "content": "hi"})], None);
    assert_eq!(req["max_tokens"], 100);
    assert!(!req.as_object().unwrap().contains_key("max_completion_tokens"));
}

#[test]
fn max_completion_tokens_field_name() {
    let mut cfg = base_config();
    cfg.max_tokens_field = MaxTokensField::MaxCompletionTokens;
    cfg.limit_output = Some(50);
    let req = build_request(&cfg, &[json!({"role": "user", "content": "hi"})], None);
    assert_eq!(req["max_completion_tokens"], 50);
    assert!(!req.as_object().unwrap().contains_key("max_tokens"));
}

#[test]
fn no_tool_choice_thinking_cache_control() {
    let cfg = base_config();
    let req = build_request(
        &cfg,
        &[json!({"role": "user", "content": "hi"})],
        Some(&[json!({
            "type": "function",
            "function": {"name": "t", "parameters": {"type": "object"}}
        })]),
    );
    assert!(!req.as_object().unwrap().contains_key("tool_choice"));
    assert!(!req.as_object().unwrap().contains_key("thinking"));
    assert!(!req.as_object().unwrap().contains_key("cache_control"));
    assert_eq!(req["tools"][0]["function"]["name"], "t");
}

#[test]
fn effort_only_sent_when_in_levels() {
    let mut cfg = base_config();
    cfg.effort = Some("high".into());
    cfg.effort_levels = vec!["low".into(), "high".into()];
    let req = build_request(&cfg, &[json!({"role": "user", "content": "hi"})], None);
    assert_eq!(req["reasoning_effort"], "high");

    let mut cfg = base_config();
    cfg.effort = Some("high".into());
    cfg.effort_levels = vec!["low".into()];
    let req = build_request(&cfg, &[json!({"role": "user", "content": "hi"})], None);
    assert!(!req.as_object().unwrap().contains_key("reasoning_effort"));
}

#[test]
fn adjacent_user_messages_merged_with_blank_line() {
    let cfg = base_config();
    let req = build_request(
        &cfg,
        &[
            json!({"role": "user", "content": "a"}),
            json!({"role": "user", "content": "b"}),
        ],
        None,
    );
    let msgs = req["messages"].as_array().unwrap();
    assert_eq!(msgs.len(), 1);
    assert_eq!(msgs[0]["content"], "a\n\nb");
}

#[test]
fn thinking_blocks_and_is_error_removed() {
    let cfg = base_config();
    let req = build_request(
        &cfg,
        &[
            json!({
                "role": "assistant",
                "content": "ok",
                "thinking_blocks": [{"type": "thinking", "thinking": "x"}],
            }),
            json!({"role": "tool", "tool_call_id": "c1", "content": "boom", "is_error": true}),
        ],
        None,
    );
    let msgs = req["messages"].as_array().unwrap();
    assert!(!msgs[0].as_object().unwrap().contains_key("thinking_blocks"));
    assert_eq!(msgs[1]["content"], "Error: boom");
    assert!(!msgs[1].as_object().unwrap().contains_key("is_error"));
}

#[test]
fn is_error_with_existing_error_prefix_not_doubled() {
    let cfg = base_config();
    let req = build_request(
        &cfg,
        &[json!({"role": "tool", "tool_call_id": "c1", "content": "Error: boom", "is_error": true})],
        None,
    );
    let msgs = req["messages"].as_array().unwrap();
    assert_eq!(msgs[0]["content"], "Error: boom");
}

#[test]
fn tool_id_sanitized_and_unique() {
    let cfg = base_config();
    let req = build_request(
        &cfg,
        &[json!({
            "role": "assistant",
            "content": "",
            "tool_calls": [
                {"id": "functions.Read:0", "type": "function", "function": {"name": "Read", "arguments": "{}"}},
                {"id": "functions_Read_0", "type": "function", "function": {"name": "Read", "arguments": "{}"}},
            ],
        })],
        None,
    );
    let msgs = req["messages"].as_array().unwrap();
    let blocks = msgs[0]["content"].as_array().unwrap();
    let id0 = blocks[0]["id"].as_str().unwrap();
    let id1 = blocks[1]["id"].as_str().unwrap();
    assert!(id0.chars().all(is_id_char), "{id0} 含非法字元");
    assert!(id1.chars().all(is_id_char), "{id1} 含非法字元");
    assert_ne!(id0, id1, "不同原 id 不得變成相同值");
}
