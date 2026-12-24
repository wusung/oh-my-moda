//! REQ-221 FR-221-08 優先順序單元測試（不讀真實憑證檔；憑證庫以閉包注入）。
use super::*;
use crate::settings::EndpointSource;

fn store_with(key: &'static str) -> impl FnOnce(&str) -> Option<(String, String)> {
    move |p: &str| (p == DEFAULT_PROVIDER).then(|| (key.to_string(), "ApiKey".to_string()))
}

/// 端點固定為 `OMMD_BASE_URL`；端點與金鑰的搭配在 `key_policy/tests.rs` 測試。
fn resolve(s: &Settings, store: impl FnOnce(&str) -> Option<(String, String)>) -> ResolvedKey {
    let endpoint = Endpoint { url: "https://llm.example.com".into(), source: EndpointSource::OmmdBaseUrl };
    resolve_with(s, &endpoint, "moda", store, || None).unwrap().key.unwrap()
}

#[test]
fn providers_api_key_beats_store() {
    let mut s = Settings::default();
    s.providers.insert("moda".into(), ProviderSettings { api_key: "cfg-key".into() });
    let r = resolve(&s, |_| panic!("前面已有金鑰時不讀憑證庫"));
    assert_eq!(r.value, "cfg-key");
    assert_eq!(r.source, KeySource::ProviderConfig);
}

#[test]
fn legacy_model_api_key_is_config_layer() {
    let mut s = Settings::default();
    s.model.api_key = "legacy-key".into();
    let r = resolve(&s, store_with("store-key"));
    assert_eq!((r.value.as_str(), r.source), ("legacy-key", KeySource::Config));
}

#[test]
fn store_used_when_no_config_key() {
    let r = resolve(&Settings::default(), store_with("store-key"));
    assert_eq!(r.value, "store-key");
    assert_eq!(r.source, KeySource::CredentialStore { method: "ApiKey".into() });
}

#[test]
fn other_provider_config_is_ignored() {
    let mut s = Settings::default();
    s.providers.insert("other".into(), ProviderSettings { api_key: "x".into() });
    let r = resolve(&s, store_with("store-key"));
    assert_eq!(r.value, "store-key");
}

#[test]
fn store_json_prefers_oauth_and_matches_provider() {
    let json = r#"{"version":1,"credentials":[
        {"provider":"other","method":"ApiKey","created_at":"t","value":"o"},
        {"provider":"moda","method":"ApiKey","created_at":"t","value":"k"},
        {"provider":"moda","method":"OAuth","created_at":"t","value":"tok"}]}"#;
    assert_eq!(store_key_from_json(json, "moda"), Some(("tok".into(), "OAuth".into())));
    assert_eq!(store_key_from_json(json, "other"), Some(("o".into(), "ApiKey".into())));
    assert_eq!(store_key_from_json(json, "none"), None);
    assert_eq!(store_key_from_json("not json", "moda"), None);
}

#[test]
fn resolved_key_debug_hides_value() {
    let r = ResolvedKey { value: "secret-value".into(), source: KeySource::Config };
    assert!(!format!("{r:?}").contains("secret-value"));
}

/// REQ-079：讀回 `setup-token` 儲存檔；空值與壞檔視為沒有。
#[test]
fn setup_token_is_read_from_its_file_format() {
    let token = |s: &str| setup_token_from_json(s);
    assert_eq!(token(r#"{"version":1,"token":"fake","created_at":"2026-12-17T00:00:00+00:00"}"#).as_deref(), Some("fake"));
    for bad in [r#"{"version":1,"token":""}"#, r#"{"version":1}"#, "not json"] {
        assert_eq!(token(bad), None, "{bad}");
    }
}
