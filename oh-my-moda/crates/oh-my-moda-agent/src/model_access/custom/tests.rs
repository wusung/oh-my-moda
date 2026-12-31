//! 設定到 `ChatConfig` 的對應。實際請求由 CLI 的 `d330_custom_provider` 整合測試涵蓋。

use super::*;
use serde_json::{json, Value};

fn config_of(provider: Value, model: &str) -> Result<ChatConfig, String> {
    let mut settings = Settings::default();
    settings.providers.insert("acme".into(), serde_json::from_value(provider).unwrap());
    let target = ProviderRef { provider: "acme".into(), model: model.into(), endpoint: None };
    config(&settings, &settings.providers["acme"], &target)
}

#[test]
fn settings_are_mapped() {
    let provider = json!({"baseURL": "https://acme.test/v1/", "apiKey": "FAKE-D330-CUSTOM",
        "models": {"org/m1": {"limit": {"context": 1000, "output": 50}}}});
    let c = config_of(provider.clone(), "org/m1").unwrap();
    assert_eq!((c.provider_id.as_str(), c.base_url.as_str(), c.model.as_str()), ("acme", "https://acme.test/v1", "org/m1"));
    assert_eq!((c.limit_context, c.limit_output), (Some(1000), Some(50)));
    assert_eq!(c.key_source.as_deref(), Some("providers.acme.apiKey"));
    let other = config_of(provider, "m2").unwrap();
    assert_eq!((other.limit_context, other.limit_output), (None, None));
}

/// 模型層優先於供應商層；都沒寫時只有 `api.openai.com` 用 `max_completion_tokens`。
#[test]
fn the_output_limit_field_follows_the_settings() {
    let field = |url: &str, provider: Option<&str>, model: Option<&str>| {
        let mut value = json!({"baseURL": url});
        if let Some(name) = provider {
            value["compatibility"] = json!({"maxTokensField": name});
        }
        if let Some(name) = model {
            value["models"] = json!({"m1": {"compatibility": {"maxTokensField": name}}});
        }
        config_of(value, "m1").unwrap().max_tokens_field.as_str()
    };
    let (acme, openai) = ("https://acme.test/v1", "https://api.openai.com/v1");
    let (short, long) = ("max_tokens", "max_completion_tokens");
    assert_eq!(field(acme, None, None), short);
    assert_eq!(field(openai, None, None), long);
    assert_eq!(field("https://api.openai.com.acme.test/v1", None, None), short);
    assert_eq!(field(acme, Some(long), None), long);
    assert_eq!(field(openai, Some(short), None), short);
    assert_eq!(field(acme, Some(long), Some(short)), short);
}

/// 不能使用的標頭回錯，訊息不含值。對照：一般標頭可以。
#[test]
fn a_forbidden_header_is_an_error() {
    let with = |name: &str| config_of(json!({"baseURL": "https://acme.test/v1", "headers": {name: "FAKE-D330-HEADER"}}), "m1");
    let err = with("Authorization").unwrap_err();
    assert!(err.contains("provider 'acme'") && err.contains("Authorization") && !err.contains("FAKE-D330-HEADER"), "{err}");
    assert!(with("X-Team").is_ok());
}

/// `api` 欄位優先於主機；沒寫時 `api.openai.com` 用 `Responses`，其他用 `ChatCompletions`。
#[test]
fn protocol_follows_api_and_host() {
    let proto = |provider: Value| config_of(provider, "m1").unwrap().protocol;
    assert_eq!(proto(json!({"baseURL": "https://api.openai.com/v1"})), Protocol::Responses);
    assert_eq!(proto(json!({"baseURL": "https://API.OpenAI.com/v1"})), Protocol::Responses);
    assert_eq!(proto(json!({"baseURL": "https://api.openai.com.example.net/v1"})), Protocol::ChatCompletions);
    assert_eq!(proto(json!({"baseURL": "https://proxy.example/api.openai.com"})), Protocol::ChatCompletions);
    assert_eq!(proto(json!({"baseURL": "https://acme.test/v1"})), Protocol::ChatCompletions);
    assert_eq!(proto(json!({"baseURL": "https://api.openai.com/v1", "api": "chat-completions"})), Protocol::ChatCompletions);
    assert_eq!(proto(json!({"baseURL": "https://acme.test/v1", "api": "responses"})), Protocol::Responses);
}

/// 模型層 `reasoning.supported` 優先於供應商層（純函式，不讀環境）。
#[test]
fn reasoning_supported_model_takes_priority() {
    let caps = |supported: bool| json!({"reasoning": {"supported": supported}});
    let provider = |model_caps: Option<Value>, provider_caps: Option<Value>| {
        let mut p = json!({"baseURL": "https://acme.test/v1"});
        if let Some(c) = model_caps {
            p["models"] = json!({"m1": {"capabilities": c}});
        }
        if let Some(c) = provider_caps {
            p["capabilities"] = c;
        }
        serde_json::from_value(p).unwrap()
    };
    assert!(!reasoning_supported(&provider(Some(caps(false)), Some(caps(true))), "m1"), "模型 false＋供應商 true → false");
    assert!(reasoning_supported(&provider(Some(caps(true)), Some(caps(false))), "m1"), "模型 true＋供應商 false → true");
    assert!(reasoning_supported(&provider(None, Some(caps(true))), "m1"), "模型沒寫＋供應商 true → true");
    assert!(!reasoning_supported(&provider(None, None), "m1"), "都沒寫 → false");
}
