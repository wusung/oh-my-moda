use super::*;
use crate::settings::provider::definition::ProviderSettings;

fn provider_settings(base_url: &str) -> ProviderSettings {
    ProviderSettings { base_url: base_url.to_string(), ..Default::default() }
}

#[test]
fn provider_model_maps_to_provider_and_endpoint() {
    let mut s = Settings::default();
    s.providers.insert("acme".to_string(), provider_settings("https://acme.example.com/v1"));
    let r = resolve_provider(&s, "acme/org/m1");
    assert_eq!(r.provider, "acme");
    assert_eq!(r.model, "org/m1");
    assert_eq!(r.endpoint.as_deref(), Some("https://acme.example.com/v1"));
}

#[test]
fn slash_in_model_name_is_kept_after_first_slash() {
    let mut s = Settings::default();
    s.providers.insert("openrouter".to_string(), provider_settings("https://openrouter.ai/api/v1"));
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
fn provider_id_validation() {
    assert!(is_valid_provider_id("acme"));
    assert!(is_valid_provider_id("open-router_1"));
    assert!(!is_valid_provider_id("OpenAI")); // 大寫不允許
    assert!(!is_valid_provider_id("-acme"));  // 以符號開頭不允許
    assert!(!is_valid_provider_id(""));       // 空不允許
    assert!(is_valid_provider_id("wafer.ai")); // `.` 允許在非首字元（FR-323-02，AC-41）
    assert!(!is_valid_provider_id(".acme"));   // `.` 開頭不允許
    assert!(is_valid_provider_id("wafer.ai")); // `.` 允許在非首字元（FR-323-02，AC-41）
    assert!(!is_valid_provider_id(".acme"));   // `.` 開頭不允許
    let long = "a".repeat(65);
    assert!(!is_valid_provider_id(&long));    // 超過 64 字元
    let max = "a".repeat(64);
    assert!(is_valid_provider_id(&max));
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
fn provider_defined_true_for_moda_and_known() {
    let s = Settings::default();
    assert!(s.provider_defined("moda"));
    assert!(!s.provider_defined("acme"));

    let mut s2 = Settings::default();
    s2.providers.insert("acme".to_string(), ProviderSettings::default());
    assert!(s2.provider_defined("acme"));
    assert!(s2.provider_defined("moda"));
}

#[test]
fn provider_defined_true_for_disabled() {
    let mut s = Settings::default();
    s.providers_disabled.insert("acme".to_string(), "test".to_string());
    assert!(s.provider_defined("acme"));
    assert_eq!(s.disabled_reason("acme"), Some("test"));
    assert_eq!(s.disabled_reason("nonexistent"), None);
}
