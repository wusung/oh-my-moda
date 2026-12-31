use super::*;
use crate::chat_completions::protocol::Protocol;

#[test]
fn default_max_tokens_field_is_max_tokens() {
    let cfg = ChatConfig::default();
    assert_eq!(cfg.max_tokens_field, MaxTokensField::MaxTokens);
    assert_eq!(cfg.max_tokens_field.as_str(), "max_tokens");
}

#[test]
fn max_completion_tokens_field_as_str() {
    assert_eq!(
        MaxTokensField::MaxCompletionTokens.as_str(),
        "max_completion_tokens"
    );
}

#[test]
fn config_debug_lists_names_not_values() {
    let mut headers = ExtraHeaders::new();
    headers.insert("X-Team", "sentinel-7f3a").unwrap();
    let cfg = ChatConfig {
        provider_id: "acme".into(),
        base_url: "https://example.com/v1".into(),
        model: "m1".into(),
        version: "0.12.0".into(),
        headers,
        max_tokens_field: MaxTokensField::MaxCompletionTokens,
        limit_output: Some(100),
        limit_context: Some(4096),
        effort: Some("high".into()),
        effort_levels: vec!["low".into(), "high".into()],
        key_source: Some("env".into()),
        protocol: Protocol::default(),
        reasoning_summary: false,
    };
    let debug = format!("{cfg:?}");
    assert!(debug.contains("x-team"), "Debug 應列出標頭名稱：{debug}");
    assert!(!debug.contains("sentinel-7f3a"), "Debug 不得印出標頭值：{debug}");
    assert!(!debug.contains("https://example.com/v1"), "Debug 不得印出 base_url 值：{debug}");
    assert!(debug.contains("example.com"), "Debug 應印出 base_url 主機：{debug}");
}

#[test]
fn extra_headers_debug_lists_names_not_values() {
    let h = ExtraHeaders::parse("X-Team", "sentinel-7f3a").unwrap();
    let debug = format!("{h:?}");
    assert!(debug.contains("x-team"), "{debug}");
    assert!(!debug.contains("sentinel-7f3a"), "{debug}");
}
