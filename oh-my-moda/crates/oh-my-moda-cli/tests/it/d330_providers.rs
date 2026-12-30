//! D-330 第 1a 批整合測試：供應商定義與 `provider/model` 名稱解析。
//! 直接建構 Settings，不連外網，不依賴檔案系統。

use std::collections::BTreeMap;

use oh_my_moda_config::settings::{
    check_base_url, resolve_provider, ProviderRef, ProviderSettings, Settings,
};

fn provider_with_base_url(base_url: &str) -> ProviderSettings {
    ProviderSettings { base_url: base_url.to_string(), ..Default::default() }
}

#[test]
fn resolve_provider_maps_custom_provider_and_endpoint() {
    let mut s = Settings::default();
    s.providers.insert("acme".to_string(), provider_with_base_url("https://acme.example.com/v1"));

    assert!(s.provider_defined("acme"));
    assert!(s.provider_defined("moda"));
    assert!(!s.provider_defined("nonexistent"));

    let r = resolve_provider(&s, "acme/org/m1");
    assert_eq!(r.provider, "acme");
    assert_eq!(r.model, "org/m1");
    assert_eq!(r.endpoint.as_deref(), Some("https://acme.example.com/v1"));
}

#[test]
fn resolve_provider_keeps_slash_in_model_name() {
    let mut s = Settings::default();
    s.providers.insert("openrouter".to_string(), provider_with_base_url("https://openrouter.ai/api/v1"));

    let r = resolve_provider(&s, "openrouter/qwen/qwen3-coder");
    assert_eq!(r.provider, "openrouter");
    assert_eq!(r.model, "qwen/qwen3-coder");
    assert_eq!(r.endpoint.as_deref(), Some("https://openrouter.ai/api/v1"));
}

#[test]
fn undefined_provider_falls_back_to_moda() {
    let s = Settings::default();
    let r = resolve_provider(&s, "openai/gpt-4");
    assert_eq!(r.provider, "moda");
    assert_eq!(r.model, "openai/gpt-4");
    assert_eq!(r.endpoint, None);
}

#[test]
fn no_slash_is_treated_as_moda_model() {
    let s = Settings::default();
    let r = resolve_provider(&s, "sonnet");
    assert_eq!(r.provider, "moda");
    assert_eq!(r.model, "sonnet");
    assert_eq!(r.endpoint, None);
}

#[test]
fn provider_without_base_url_has_no_endpoint() {
    let mut s = Settings::default();
    s.providers.insert("ollama".to_string(), ProviderSettings::default());

    let r = resolve_provider(&s, "ollama/llama3");
    assert_eq!(r.provider, "ollama");
    assert_eq!(r.model, "llama3");
    assert_eq!(r.endpoint, None);
}

#[test]
fn disabled_provider_still_defined() {
    let mut s = Settings::default();
    s.providers_disabled.insert("acme".to_string(), "invalid baseURL".to_string());

    assert!(s.provider_defined("acme"));
    assert_eq!(s.disabled_reason("acme"), Some("invalid baseURL"));
    assert_eq!(s.disabled_reason("nonexistent"), None);
}

#[test]
fn check_base_url_accepts_https_and_localhost_http() {
    check_base_url("https://acme.example.com/v1").unwrap();
    check_base_url("http://localhost/v1").unwrap();
    check_base_url("http://127.0.0.1/v1").unwrap();
    check_base_url("http://[::1]/v1").unwrap();
}

#[test]
fn check_base_url_rejects_invalid() {
    assert!(check_base_url("http://evil.com/v1").is_err());
    assert!(check_base_url("ftp://acme.example.com/v1").is_err());
    assert!(check_base_url("https://user:pass@acme.example.com/v1").is_err());
    assert!(check_base_url("https://${X}/v1").is_err());
}

#[test]
fn provider_defined_is_false_for_aliases() {
    let s = Settings::default();
    // opus/sonnet/haiku 是模型別名，不是供應商
    assert!(!s.provider_defined("opus"));
    assert!(!s.provider_defined("sonnet"));
    assert!(!s.provider_defined("haiku"));
}

#[test]
fn provider_ref_debug_hides_api_key() {
    let mut s = Settings::default();
    s.providers.insert(
        "acme".to_string(),
        ProviderSettings { api_key: "sk-secret".to_string(), ..Default::default() },
    );
    let dbg = format!("{:?}", s.providers["acme"]);
    assert!(!dbg.contains("sk-secret"));
    assert!(dbg.contains("<secret>"));
}
