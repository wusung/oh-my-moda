use super::*;
use crate::chat_completions::config::ChatConfig;
use crate::chat_completions::protocol::Protocol;
use serde_json::{Value, json};

fn base_config() -> ChatConfig {
    ChatConfig {
        provider_id: "acme".into(),
        base_url: "https://api.openai.com".into(),
        model: "m1".into(),
        version: "1.0.0".into(),
        headers: Default::default(),
        max_tokens_field: Default::default(),
        limit_output: None,
        limit_context: None,
        effort: None,
        effort_levels: vec!["low".into(), "medium".into(), "high".into()],
        key_source: Some("env".into()),
        protocol: Protocol::Responses,
        reasoning_summary: false,
    }
}

#[test]
fn build_request_has_fixed_fields_and_no_forbidden() {
    let config = base_config();
    let prompt = json!([{"role": "user", "content": "hello"}]).to_string();
    let body = Protocol::Responses.build_request(&config, &prompt, None);
    assert_eq!(body["model"], "m1");
    assert_eq!(body["stream"], true);
    assert_eq!(body["store"], false);
    assert!(body.get("input").is_some());
    for k in [
        "include", "previous_response_id", "conversation", "background", "temperature",
        "top_p", "stream_options", "tool_choice",
    ] {
        assert!(body.get(k).is_none(), "不得送 {k}");
    }
}

#[test]
fn system_combined_into_instructions() {
    let mut config = base_config();
    let prompt = json!([
        {"role": "system", "content": "系統指令"},
        {"role": "user", "content": "你好"}
    ]).to_string();
    let body = Protocol::Responses.build_request(&config, &prompt, None);
    assert_eq!(body["instructions"], "系統指令");
}

#[test]
fn user_image_url_converted_to_input_image() {
    let config = base_config();
    let prompt = json!([{
        "role": "user",
        "content": [
            {"type": "text", "text": "看圖"},
            {"type": "image_url", "image_url": {"url": "https://example.com/a.png"}}
        ]
    }]).to_string();
    let body = Protocol::Responses.build_request(&config, &prompt, None);
    let input = body["input"].as_array().unwrap();
    let user_content = input[0]["content"].as_array().unwrap();
    assert_eq!(user_content[1]["type"], "input_image");
    assert_eq!(user_content[1]["image_url"], "https://example.com/a.png");
}

#[test]
fn reasoning_effort_only() {
    let mut config = base_config();
    config.effort = Some("medium".into());
    let prompt = json!([{"role": "user", "content": "hello"}]).to_string();
    let body = Protocol::Responses.build_request(&config, &prompt, None);
    assert_eq!(body["reasoning"], json!({"effort": "medium"}));
    assert!(body["reasoning"].get("summary").is_none());
}

#[test]
fn reasoning_summary_only() {
    let mut config = base_config();
    config.reasoning_summary = true;
    let prompt = json!([{"role": "user", "content": "hello"}]).to_string();
    let body = Protocol::Responses.build_request(&config, &prompt, None);
    assert_eq!(body["reasoning"], json!({"summary": "auto"}));
    assert!(body.get("effort").is_none());
}

#[test]
fn reasoning_effort_and_summary_together() {
    let mut config = base_config();
    config.effort = Some("high".into());
    config.reasoning_summary = true;
    let prompt = json!([{"role": "user", "content": "hello"}]).to_string();
    let body = Protocol::Responses.build_request(&config, &prompt, None);
    assert_eq!(body["reasoning"], json!({"effort": "high", "summary": "auto"}));
}

#[test]
fn reasoning_effort_not_in_levels_omitted() {
    let mut config = base_config();
    config.effort = Some("ultra".into()); // 不在 effort_levels 裡
    let prompt = json!([{"role": "user", "content": "hello"}]).to_string();
    let body = Protocol::Responses.build_request(&config, &prompt, None);
    assert!(body.get("reasoning").is_none());
}

#[test]
fn tool_without_description_omits_field() {
    let config = base_config();
    let tools = vec![json!({"name": "no_desc", "input_schema": {"type": "object"}})];
    let prompt = json!([{"role": "user", "content": "hi"}]).to_string();
    let body = Protocol::Responses.build_request(&config, &prompt, Some(&tools));
    let tools_body = body["tools"].as_array().unwrap();
    assert!(tools_body[0].get("description").is_none(), "無說明時不得送 null");
    assert_eq!(tools_body[0]["strict"], false);
}

#[test]
fn max_output_tokens_when_limit_set() {
    let mut config = base_config();
    config.limit_output = Some(1000);
    let prompt = json!([{"role": "user", "content": "hi"}]).to_string();
    let body = Protocol::Responses.build_request(&config, &prompt, None);
    assert_eq!(body["max_output_tokens"], 1000);
}
