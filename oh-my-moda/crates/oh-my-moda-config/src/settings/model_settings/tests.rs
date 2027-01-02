use super::*;

#[test]
fn debug_hides_api_key() {
    let settings = ModelSettings {
        name: "d339-model".to_string(),
        endpoint: "http://127.0.0.1:1/v1".to_string(),
        api_key: "D339-FAKE-MODEL-KEY-0001".to_string(),
        from_bare_string: false,
    };
    for rep in [format!("{:?}", &settings), format!("{:#?}", &settings)] {
        assert!(!rep.contains("D339-FAKE-MODEL-KEY-0001"), "{rep}");
        assert!(rep.contains("<secret>"), "{rep}");
        assert!(rep.contains("d339-model"), "{rep}");
        assert!(rep.contains("127.0.0.1"), "{rep}");
    }

    let no_key = ModelSettings { api_key: String::new(), ..settings };
    let rep = format!("{:?}", &no_key);
    assert!(!rep.contains("<secret>"), "{rep}");
    assert!(!rep.contains("D339-FAKE-MODEL-KEY-0001"), "{rep}");
}

#[test]
fn object_with_only_name_parses_and_defaults_endpoint_api_key() {
    // D-132：物件形式只有 `name` 時，endpoint 與 api_key 可省略，預設為空字串（即用預設值）。
    let s: ModelSettings = serde_json::from_str(r#"{"name": "d132-model"}"#).unwrap();
    assert_eq!(s.name, "d132-model");
    assert_eq!(s.endpoint, "");
    assert_eq!(s.api_key, "");
    assert!(!s.from_bare_string);
}

#[test]
fn object_with_name_and_empty_endpoint_parses() {
    let s: ModelSettings =
        serde_json::from_str(r#"{"name": "d132-model", "endpoint": ""}"#).unwrap();
    assert_eq!(s.name, "d132-model");
    assert_eq!(s.endpoint, "");
    assert_eq!(s.api_key, "");
}

#[test]
fn object_with_name_and_empty_api_key_parses() {
    let s: ModelSettings =
        serde_json::from_str(r#"{"name": "d132-model", "api_key": ""}"#).unwrap();
    assert_eq!(s.name, "d132-model");
    assert_eq!(s.endpoint, "");
    assert_eq!(s.api_key, "");
}

#[test]
fn object_with_name_endpoint_api_key_all_present() {
    let s: ModelSettings = serde_json::from_str(
        r#"{"name": "d132-model", "endpoint": "http://127.0.0.1:1/v1", "api_key": "sk-test"}"#,
    )
    .unwrap();
    assert_eq!(s.name, "d132-model");
    assert_eq!(s.endpoint, "http://127.0.0.1:1/v1");
    assert_eq!(s.api_key, "sk-test");
}

/// D-409：自訂供應商的預設模型，封鎖只寫模型名稱也要生效；未設定的供應商維持現狀。
#[test]
fn d409_default_resolution_knows_custom_providers() {
    use crate::model_policy::DefaultResolution;
    let mut settings = crate::settings::Settings::default();
    let provider = serde_json::from_value(serde_json::json!({"baseURL": "https://acme.example.com/v1"})).unwrap();
    settings.providers.insert("acme".to_string(), provider);
    settings.model_policy.denied = vec!["m1".to_string()];
    assert_eq!(settings.resolve_default("acme/m1"), DefaultResolution::Blocked);
    assert_eq!(settings.resolve_default("acme/m2"), DefaultResolution::Unchanged);
    assert_eq!(settings.resolve_default("other/m1"), DefaultResolution::Unchanged);

    settings.model_policy.enforce = true;
    settings.model_policy.available = Some(vec!["acme/m1".to_string(), "acme/m3".to_string()]);
    let to = DefaultResolution::Rerouted { from: "acme/m1".to_string(), to: "acme/m3".to_string() };
    assert_eq!(settings.resolve_default("acme/m1"), to);
}
