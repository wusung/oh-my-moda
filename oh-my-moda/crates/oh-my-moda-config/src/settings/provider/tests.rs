use super::*;
use crate::settings::provider::definition::ProviderSettings;

fn provider_settings(base_url: &str) -> ProviderSettings {
    ProviderSettings { base_url: base_url.to_string(), ..Default::default() }
}

#[test]
fn provider_model_maps_to_provider_and_endpoint() {
    let mut s = Settings::default();
    s.providers.insert("acme".to_string(), provider_settings("https://acme.example.com/v1"));
    let r = resolve_provider(&s, "acme/org/m1").unwrap();
    assert_eq!(r.provider, "acme");
    assert_eq!(r.model, "org/m1");
    assert_eq!(r.endpoint.as_deref(), Some("https://acme.example.com/v1"));
}

#[test]
fn slash_in_model_name_is_kept_after_first_slash() {
    let mut s = Settings::default();
    s.providers.insert("openrouter".to_string(), provider_settings("https://openrouter.ai/api/v1"));
    let r = resolve_provider(&s, "openrouter/qwen/qwen3-coder").unwrap();
    assert_eq!(r.provider, "openrouter");
    assert_eq!(r.model, "qwen/qwen3-coder");
    assert_eq!(r.endpoint.as_deref(), Some("https://openrouter.ai/api/v1"));
}

#[test]
fn undefined_provider_falls_back_to_moda() {
    let s = Settings::default();
    let r = resolve_provider(&s, "openai/gpt-4").unwrap();
    assert_eq!(r.provider, "moda");
    assert_eq!(r.model, "openai/gpt-4");
    assert_eq!(r.endpoint, None);
}

#[test]
fn no_slash_is_treated_as_moda_model() {
    let s = Settings::default();
    let r = resolve_provider(&s, "sonnet").unwrap();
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
    let r = resolve_provider(&s, "ollama/llama3").unwrap();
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

#[test]
fn resolve_provider_custom_model_hash_is_error() {
    let mut s = Settings::default();
    s.providers.insert("acme".to_string(), provider_settings("https://acme.example.com/v1"));

    // 定義的自訂供應商，模型名稱含 # → Err，訊息含供應商 id 與 #
    let r = resolve_provider(&s, "acme/m1#high");
    assert!(r.is_err());
    let err = r.unwrap_err();
    assert!(err.contains("acme"));
    assert!(err.contains("#"));

    // 對照：不含 # 可用
    let r = resolve_provider(&s, "acme/m1").unwrap();
    assert_eq!(r.provider, "acme");
    assert_eq!(r.model, "m1");

    // moda/x#y 不受限，provider 為 moda，模型保留 #high
    let r = resolve_provider(&s, "moda/m1#high").unwrap();
    assert_eq!(r.provider, "moda");
    assert_eq!(r.model, "m1#high");

    // 無斜線當作 moda 模型，不受限
    let r = resolve_provider(&s, "m1#high").unwrap();
    assert_eq!(r.provider, "moda");
    assert_eq!(r.model, "m1#high");

    // 未定義的 openai/x#y 不受限
    let r = resolve_provider(&s, "openai/m1#high").unwrap();
    assert_eq!(r.provider, "moda");
    assert_eq!(r.model, "openai/m1#high");
}

#[test]
fn debug_hides_base_url_query() {
    let settings = ProviderSettings { base_url: "https://acme.example.com/v1?token=D339-FAKE-PROVIDER-QUERY-0005".to_string(), ..Default::default() };
    let rep = format!("{:?}", &settings);
    assert!(!rep.contains("D339-FAKE-PROVIDER-QUERY-0005"), "{rep}");
    assert!(rep.contains("acme.example.com"), "{rep}");
}

#[test]
fn resolve_provider_disabled_custom_model_hash_is_error() {
    let mut s = Settings::default();
    s.providers_disabled.insert("acme".to_string(), "test".to_string());

    // 停用中的自訂供應商也算已定義，含 # 仍回 Err
    let r = resolve_provider(&s, "acme/m1#high");
    assert!(r.is_err());
    let err = r.unwrap_err();
    assert!(err.contains("acme"));
    assert!(err.contains("#"));
}
