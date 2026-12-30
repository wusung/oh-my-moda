use super::*;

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
fn config_fields_are_settable() {
    let cfg = ChatConfig {
        provider_id: "acme".into(),
        base_url: "https://example.com/v1".into(),
        model: "m1".into(),
        version: "0.12.0".into(),
        headers: ExtraHeaders::new(),
        max_tokens_field: MaxTokensField::MaxCompletionTokens,
        limit_output: Some(100),
        limit_context: Some(4096),
        effort: Some("high".into()),
        effort_levels: vec!["low".into(), "high".into()],
        key_source: Some("env".into()),
    };
    assert_eq!(cfg.provider_id, "acme");
    assert_eq!(cfg.base_url, "https://example.com/v1");
    assert_eq!(cfg.model, "m1");
    assert_eq!(cfg.version, "0.12.0");
    assert_eq!(cfg.max_tokens_field, MaxTokensField::MaxCompletionTokens);
    assert_eq!(cfg.limit_output, Some(100));
    assert_eq!(cfg.limit_context, Some(4096));
    assert_eq!(cfg.effort.as_deref(), Some("high"));
    assert_eq!(cfg.effort_levels.len(), 2);
    assert_eq!(cfg.key_source.as_deref(), Some("env"));
}
