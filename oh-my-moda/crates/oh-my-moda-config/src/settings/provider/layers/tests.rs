use super::*;
use crate::settings::Settings;

fn settings_with_providers(providers: ProvidersSettings, disabled: BTreeMap<String, String>) -> Settings {
    let mut s = Settings::default();
    s.providers = providers;
    s.providers_disabled = disabled;
    s
}

#[test]
fn merge_providers_across_layers_highest_wins() {
    let low = settings_with_providers(
        ProvidersSettings::from([("acme".to_string(), ProviderSettings { base_url: "https://low.acme/v1".to_string(), ..Default::default() })]),
        BTreeMap::new(),
    );
    let high = settings_with_providers(
        ProvidersSettings::from([("acme".to_string(), ProviderSettings { base_url: "https://high.acme/v1".to_string(), ..Default::default() })]),
        BTreeMap::new(),
    );
    let mut base = Settings::default();
    merge_providers_across_layers(&mut base, &[("user".to_string(), PathBuf::from("user.json"), low), ("custom".to_string(), PathBuf::from("custom.json"), high)]);
    assert_eq!(base.providers["acme"].base_url, "https://high.acme/v1");
}

#[test]
fn merge_providers_across_layers_keeps_low_layer_unique() {
    let low = settings_with_providers(
        ProvidersSettings::from([("acme".to_string(), ProviderSettings::default())]),
        BTreeMap::new(),
    );
    let high = settings_with_providers(
        ProvidersSettings::from([("openrouter".to_string(), ProviderSettings::default())]),
        BTreeMap::new(),
    );
    let mut base = Settings::default();
    merge_providers_across_layers(&mut base, &[("user".to_string(), PathBuf::from("user.json"), low), ("custom".to_string(), PathBuf::from("custom.json"), high)]);
    assert!(base.providers.contains_key("acme"));
    assert!(base.providers.contains_key("openrouter"));
}

#[test]
fn merge_providers_across_layers_disabled_removes_from_providers() {
    let low = settings_with_providers(
        ProvidersSettings::from([("acme".to_string(), ProviderSettings::default())]),
        BTreeMap::new(),
    );
    let high = settings_with_providers(
        ProvidersSettings::new(),
        BTreeMap::from([("acme".to_string(), "invalid baseURL".to_string())]),
    );
    let mut base = Settings::default();
    merge_providers_across_layers(&mut base, &[("user".to_string(), PathBuf::from("user.json"), low), ("custom".to_string(), PathBuf::from("custom.json"), high)]);
    assert!(!base.providers.contains_key("acme"));
    assert_eq!(base.providers_disabled["acme"], "invalid baseURL");
}

#[test]
fn is_restricted_layer_project_and_local() {
    assert!(is_restricted_layer("project"));
    assert!(is_restricted_layer("local"));
    assert!(!is_restricted_layer("user"));
    assert!(!is_restricted_layer("custom"));
    assert!(!is_restricted_layer("managed"));
}
