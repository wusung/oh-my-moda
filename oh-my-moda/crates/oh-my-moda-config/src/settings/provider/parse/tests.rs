use super::*;
use serde_json::json;

fn parse_providers(value: serde_json::Value) -> ProviderLayerParse {
    parse_providers_section(Some(&value))
}

#[test]
fn empty_providers_section_returns_empty() {
    let result = parse_providers(json!({}));
    assert!(result.providers.is_empty());
    assert!(result.disabled.is_empty());
    assert!(result.notices.is_empty());
}

#[test]
fn none_value_returns_empty() {
    let result = parse_providers_section(None);
    assert!(result.providers.is_empty());
    assert!(result.disabled.is_empty());
    assert!(result.notices.is_empty());
}

#[test]
fn some_non_object_returns_one_notice() {
    let result = parse_providers_section(Some(&json!([])));
    assert!(result.providers.is_empty());
    assert!(result.disabled.is_empty());
    assert_eq!(result.notices.len(), 1);
    assert!(result.notices[0].contains("必須是 JSON 物件"));
}

#[test]
fn valid_custom_provider_is_parsed() {
    let result = parse_providers(json!({
        "acme": {
            "apiKey": "sk-test",
            "baseURL": "https://acme.example.com/v1",
            "name": "Acme"
        }
    }));
    assert!(result.providers.contains_key("acme"));
    assert!(result.disabled.is_empty());
    let ps = &result.providers["acme"];
    assert_eq!(ps.api_key, "sk-test");
    assert_eq!(ps.base_url, "https://acme.example.com/v1");
    assert_eq!(ps.name, "Acme");
}

#[test]
fn invalid_provider_id_is_disabled() {
    let result = parse_providers_section(Some(&json!({
        "OpenAI": { "apiKey": "sk" }
    })));
    assert!(result.providers.is_empty());
    assert!(result.disabled.contains_key("OpenAI"));
    assert!(!result.notices.is_empty());
    // 訊息不含金鑰值
    for n in &result.notices {
        assert!(!n.contains("sk"));
    }
}

#[test]
fn invalid_base_url_is_disabled() {
    let result = parse_providers_section(Some(&json!({
        "acme": { "apiKey": "sk", "baseURL": "http://evil.com/v1" }
    })));
    assert!(result.providers.is_empty());
    assert!(result.disabled.contains_key("acme"));
}

#[test]
fn invalid_api_is_disabled_without_value() {
    let result = parse_providers_section(Some(&json!({
        "acme": { "apiKey": "sk", "baseURL": "https://acme.example.com/v1", "api": "FAKE-API-330" }
    })));
    assert!(result.providers.is_empty());
    assert!(result.disabled.contains_key("acme"));
    // 原因不含設定值
    for n in &result.notices {
        assert!(!n.contains("FAKE-API-330"));
    }
}

#[test]
fn moda_only_accepts_apikey() {
    let result = parse_providers_section(Some(&json!({
        "moda": { "apiKey": "sk", "baseURL": "https://x.com/v1" }
    })));
    // moda 的 baseURL 被忽略，只保留 apiKey
    assert!(result.providers.contains_key("moda"));
    assert_eq!(result.providers["moda"].api_key, "sk");
    assert!(result.providers["moda"].base_url.is_empty());
    // baseURL 被忽略產生一則 notice
    assert_eq!(
        result.notices.iter().filter(|n| n.contains("baseURL")).count(),
        1
    );
}

#[test]
fn unrecognized_key_warns_but_provider_still_usable() {
    let result = parse_providers_section(Some(&json!({
        "acme": { "apiKey": "sk", "baseURL": "https://acme.example.com/v1", "unknownKey": "value" }
    })));
    assert!(result.providers.contains_key("acme"));
    // 警告只提鍵名不含值
    assert!(result.notices.iter().any(|n| n.contains("unknownKey")));
    assert!(!result.notices.iter().any(|n| n.contains("value")));
}

#[test]
fn api_only_chat_completions_accepted() {
    let result = parse_providers(json!({
        "acme": { "apiKey": "sk", "baseURL": "https://acme.example.com/v1", "api": "chat-completions" }
    }));
    assert!(result.providers.contains_key("acme"));
    assert_eq!(result.providers["acme"].api, Some("chat-completions".to_string()));
}

#[test]
fn api_non_chat_completions_disabled() {
    let result = parse_providers_section(Some(&json!({
        "acme": { "apiKey": "sk", "baseURL": "https://acme.example.com/v1", "api": "completions" }
    })));
    assert!(result.providers.is_empty());
    assert!(result.disabled.contains_key("acme"));
    assert!(result.disabled["acme"].contains("api"));
}

#[test]
fn api_responses_accepted() {
    let result = parse_providers(json!({
        "acme": { "apiKey": "sk", "baseURL": "https://acme.example.com/v1", "api": "responses" }
    }));
    assert!(result.providers.contains_key("acme"));
    assert_eq!(result.providers["acme"].api, Some("responses".to_string()));
}

#[test]
fn models_with_hash_disables_provider() {
    let result = parse_providers_section(Some(&json!({
        "acme": {
            "apiKey": "sk",
            "baseURL": "https://acme.example.com/v1",
            "models": {
                "good-model": { "name": "good" },
                "bad#model": { "name": "bad" }
            }
        },
        "beta": { "apiKey": "sk2", "baseURL": "https://beta.example.com/v1" }
    })));
    // 含 # 的模型鍵使該供應商停用，不在 providers 裡
    assert!(!result.providers.contains_key("acme"));
    assert!(result.disabled.contains_key("acme"));
    assert!(result.disabled["acme"].contains("bad#model"));
    assert!(result.disabled["acme"].contains("#"));
    // 原因不含設定值
    for n in &result.notices {
        assert!(!n.contains("sk"));
    }
    // 同一份設定裡另一個正常的供應商仍可用
    assert!(result.providers.contains_key("beta"));
}

#[test]
fn valid_model_entry_is_parsed() {
    let result = parse_providers_section(Some(&json!({
        "acme": {
            "apiKey": "sk",
            "baseURL": "https://acme.example.com/v1",
            "models": {
                "good-model": { "name": "good" }
            }
        }
    })));
    assert!(result.providers.contains_key("acme"));
    let models = &result.providers["acme"].models;
    assert!(models.contains_key("good-model"));
    assert_eq!(models["good-model"].name, "good");
}

#[test]
fn missing_base_url_is_disabled() {
    let result = parse_providers_section(Some(&json!({"acme": {"apiKey": "sk"}})));
    assert!(result.disabled.contains_key("acme"));
}

#[test]
fn limit_negative_or_fractional_or_overflow_is_invalid() {
    let invalid = |limit: serde_json::Value| {
        parse_providers_section(Some(&json!({
            "acme": {"apiKey": "sk", "baseURL": "https://acme.example.com/v1", "models": {"m": {"limit": limit}}}
        })))
    };
    for bad in [json!({"context": -1}), json!({"output": 1.5}), json!({"context": 4294967296i64})] {
        let r = invalid(bad.clone());
        assert!(r.disabled.contains_key("acme"), "{bad}");
    }
    let r = invalid(json!({"context": 4294967295u64, "output": 0}));
    assert!(r.providers.contains_key("acme"));
}

/// AC-323-29：移除後子程序無法運作的變數不能列在 `env`。對照：名稱相近的變數可以。
#[test]
fn variables_needed_by_subprocesses_disable_the_provider() {
    let parse = |name: &str| parse_providers(json!({"acme": {"baseURL": "https://acme.example.com/v1", "env": ["ACME_KEY", name]}}));
    for name in ["PATH", "HOME", "SHELL", "USER", "LANG", "TMPDIR", "LD_PRELOAD", "LD_LIBRARY_PATH"] {
        let result = parse(name);
        assert!(result.providers.is_empty() && result.disabled["acme"].contains(name), "{name}：{:?}", result.disabled);
    }
    for name in ["ACME_PATH", "LDAP_KEY", "LANGUAGE_KEY"] {
        let result = parse(name);
        assert!(result.disabled.is_empty() && result.providers.contains_key("acme"), "{name}：{:?}", result.disabled);
    }
}
