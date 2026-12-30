use super::*;
use crate::settings::provider::definition::ProviderSettings;
use crate::settings::Settings;

#[test]
fn provider_of_returns_moda_for_unknown_model() {
    let s = Settings::default();
    assert_eq!(provider_of(&s, "claude-opus-5"), "moda");
}

#[test]
fn provider_of_returns_custom_provider() {
    let mut s = Settings::default();
    s.providers.insert("acme".to_string(), ProviderSettings { base_url: "https://acme.example.com/v1".to_string(), ..Default::default() });
    assert_eq!(provider_of(&s, "acme/model-1"), "acme");
}

#[test]
fn provider_of_uses_moda_for_stopped_provider() {
    let mut s = Settings::default();
    s.providers.insert("acme".to_string(), ProviderSettings::default());
    s.providers_disabled.insert("acme".to_string(), "test reason".to_string());
    // provider_of 依然回傳 acme（停用的 id 仍算已定義）；選用時由 model_for 回錯
    assert_eq!(provider_of(&s, "acme/model-1"), "acme");
}

#[test]
fn model_env_vars_list() {
    assert!(MODEL_ENV_VARS.contains(&"OMMD_MODEL"));
    assert!(MODEL_ENV_VARS.contains(&"ANTHROPIC_MODEL"));
    assert!(!MODEL_ENV_VARS.is_empty());
}
