use super::*;
use serde_json::json;

fn parse_providers(value: serde_json::Value, layer: &str) -> ProviderLayerParse {
    parse_providers_section(Some(&value), layer, &mut Vec::new())
}

#[test]
fn empty_providers_section_returns_empty() {
    let result = parse_providers(json!({}), "user");
    assert!(result.providers.is_empty());
    assert!(result.disabled.is_empty());
}

#[test]
fn none_value_returns_empty() {
    let result = parse_providers_section(None, "user", &mut Vec::new());
    assert!(result.providers.is_empty());
    assert!(result.disabled.is_empty());
}

#[test]
fn valid_custom_provider_is_parsed() {
    let result = parse_providers(
        json!({
            "acme": {
                "apiKey": "sk-test",
                "baseURL": "https://acme.example.com/v1",
                "name": "Acme"
            }
        }),
        "user",
    );
    assert!(result.providers.contains_key("acme"));
    assert!(result.disabled.is_empty());
    let ps = &result.providers["acme"];
    assert_eq!(ps.api_key, "sk-test");
    assert_eq!(ps.base_url, "https://acme.example.com/v1");
    assert_eq!(ps.name, "Acme");
}

#[test]
fn invalid_provider_id_is_disabled() {
    let mut failures = Vec::new();
    let result = parse_providers_section(
        Some(&json!({
            "OpenAI": { "apiKey": "sk" }
        })),
        "user",
        &mut failures,
    );
    assert!(result.providers.is_empty());
    assert!(result.disabled.contains_key("OpenAI"));
    assert!(!failures.is_empty());
    // 訊息不含金鑰值
    for f in &failures {
        assert!(!f.contains("sk"));
    }
}

#[test]
fn invalid_base_url_is_disabled() {
    let mut failures = Vec::new();
    let result = parse_providers_section(
        Some(&json!({
            "acme": { "apiKey": "sk", "baseURL": "http://evil.com/v1" }
        })),
        "user",
        &mut failures,
    );
    assert!(result.providers.is_empty());
    assert!(result.disabled.contains_key("acme"));
}

#[test]
fn moda_only_accepts_apikey() {
    let mut failures = Vec::new();
    let result = parse_providers_section(
        Some(&json!({
            "moda": { "apiKey": "sk", "baseURL": "https://x.com/v1" }
        })),
        "user",
        &mut failures,
    );
    // moda 的 baseURL 被忽略，只保留 apiKey
    assert!(result.providers.contains_key("moda"));
    assert_eq!(result.providers["moda"].api_key, "sk");
    assert!(result.providers["moda"].base_url.is_empty());
    // baseURL 被忽略產生警告（在 failures 中）
    assert!(failures.iter().any(|f| f.contains("baseURL")));
}

#[test]
fn unrecognized_key_warns_but_provider_still_usable() {
    let mut failures = Vec::new();
    let result = parse_providers_section(
        Some(&json!({
            "acme": { "apiKey": "sk", "unknownKey": "value" }
        })),
        "user",
        &mut failures,
    );
    assert!(result.providers.contains_key("acme"));
    // 警告只提鍵名不含值
    assert!(failures.iter().any(|f| f.contains("unknownKey")));
    assert!(!failures.iter().any(|f| f.contains("value")));
}

#[test]
fn api_only_chat_completions_accepted() {
    let result = parse_providers(
        json!({
            "acme": { "apiKey": "sk", "api": "chat-completions" }
        }),
        "user",
    );
    assert!(result.providers.contains_key("acme"));
    assert_eq!(result.providers["acme"].api, Some("chat-completions".to_string()));
}

#[test]
fn api_non_chat_completions_disabled() {
    let mut failures = Vec::new();
    let result = parse_providers_section(
        Some(&json!({
            "acme": { "apiKey": "sk", "api": "completions" }
        })),
        "user",
        &mut failures,
    );
    assert!(result.providers.is_empty());
    assert!(result.disabled.contains_key("acme"));
}

#[test]
fn project_layer_ignores_non_moda() {
    let mut failures = Vec::new();
    let result = parse_providers_section(
        Some(&json!({
            "acme": { "apiKey": "sk", "baseURL": "https://acme.example.com/v1" }
        })),
        "project",
        &mut failures,
    );
    assert!(result.providers.is_empty());
    assert!(failures.iter().any(|f| f.contains("project 層忽略非")));
}

#[test]
fn local_layer_ignores_non_moda() {
    let mut failures = Vec::new();
    let result = parse_providers_section(
        Some(&json!({
            "acme": { "apiKey": "sk", "baseURL": "https://acme.example.com/v1" }
        })),
        "local",
        &mut failures,
    );
    assert!(result.providers.is_empty());
    assert!(failures.iter().any(|f| f.contains("local 層忽略非")));
}

#[test]
fn project_layer_keeps_moda() {
    let mut failures = Vec::new();
    let result = parse_providers_section(
        Some(&json!({
            "moda": { "apiKey": "sk" }
        })),
        "project",
        &mut failures,
    );
    assert!(result.providers.contains_key("moda"));
    assert_eq!(result.providers["moda"].api_key, "sk");
}

#[test]
fn models_with_hash_are_skipped() {
    let mut failures = Vec::new();
    let result = parse_providers_section(
        Some(&json!({
            "acme": {
                "apiKey": "sk",
                "models": {
                    "good-model": { "name": "good" },
                    "bad#model": { "name": "bad" }
                }
            }
        })),
        "user",
        &mut failures,
    );
    assert!(result.providers.contains_key("acme"));
    let models = &result.providers["acme"].models;
    assert!(models.contains_key("good-model"));
    assert!(!models.contains_key("bad#model"));
    assert!(failures.iter().any(|f| f.contains("`#`")));
}
