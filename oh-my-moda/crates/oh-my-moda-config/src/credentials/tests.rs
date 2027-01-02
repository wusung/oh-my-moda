//! REQ-221 FR-221-08 優先順序單元測試（不讀真實憑證檔；憑證庫以閉包注入）。
use super::*;
use crate::settings::EndpointSource;
use crate::settings::provider::definition::ProviderSettings as ProviderSettings;
use std::fs;
use tempfile;

#[test]
fn has_store_returns_false_for_missing_path() {
    let missing = tempfile::tempdir().unwrap().path().join("does-not-exist");
    assert!(!has_store(&missing));
}

#[test]
fn has_store_returns_false_for_placeholder_content() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join(".credentials.json");
    fs::write(&path, PLACEHOLDER_STORE).unwrap();
    assert!(!has_store(&path), "沙箱佔位不應被視為實際憑證庫");
}

#[test]
fn has_store_returns_true_for_real_store() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join(".credentials.json");
    fs::write(
        &path,
        "{\"version\":1,\"credentials\":[{\"provider\":\"moda\",\"method\":\"ApiKey\",\"value\":\"x\"}]}\n",
    )
    .unwrap();
    assert!(has_store(&path), "有 credentials 的檔案應為實際憑證庫");
}

#[test]
fn readable_store_path_skips_placeholder_and_falls_back() {
    // 新位置只是沙箱佔位、舊位置有實際內容 → 退回舊位置。
    let dir = tempfile::tempdir().unwrap();
    let new = dir.path().join(".ommd").join(".credentials.json");
    let legacy = dir.path().join(".moda").join("auth.json");
    fs::create_dir_all(new.parent().unwrap()).unwrap();
    fs::create_dir_all(legacy.parent().unwrap()).unwrap();
    fs::write(&new, PLACEHOLDER_STORE).unwrap();
    fs::write(
        &legacy,
        "{\"version\":1,\"credentials\":[{\"provider\":\"moda\",\"method\":\"ApiKey\",\"value\":\"legacy\"}]}\n",
    )
    .unwrap();

    // 以 monkeypatch 方式：直接驗證 readable_from 的邏輯（store_path/legacy_store_path 會指向真實 HOME）。
    let chosen = readable_from(new.clone(), Some(legacy.clone()));
    assert_eq!(chosen, legacy, "佔位的新位置應退回舊位置");

    // 新位置是實際憑證庫 → 用新位置。
    fs::write(&new, "{\"version\":1,\"credentials\":[{\"provider\":\"moda\",\"method\":\"ApiKey\",\"value\":\"x\"}]}\n").unwrap();
    let chosen = readable_from(new.clone(), Some(legacy.clone()));
    assert_eq!(chosen, PathBuf::from(&new), "實際憑證庫優先使用新位置");
}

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
    s.providers.insert("moda".into(), ProviderSettings { api_key: "cfg-key".into(), ..Default::default() });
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
    s.providers.insert("other".into(), ProviderSettings { api_key: "x".into(), ..Default::default() });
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

/// FR-323-12：非預設供應商不退回 `model.api_key`，避免跨供應商洩漏金鑰。
#[test]
fn non_moda_provider_does_not_fall_back_to_model_api_key() {
    let mut s = Settings::default();
    s.model.api_key = "model-key".into();
    s.providers.insert(
        "openai".into(),
        ProviderSettings { api_key: "openai-key".into(), ..Default::default() },
    );
    let endpoint = Endpoint { url: "https://api.openai.com/v1".into(), source: EndpointSource::Settings };
    let r = resolve_with(&s, &endpoint, "openai", |_| None, || None).unwrap().key.unwrap();
    assert_eq!(r.value, "openai-key");
    assert_eq!(r.source, KeySource::ProviderConfig);
}

/// 預設供應商（moda）保留 `model.api_key` 相容行為。
#[test]
fn moda_provider_uses_model_api_key_fallback() {
    let mut s = Settings::default();
    s.model.api_key = "model-key".into();
    let endpoint = Endpoint { url: "https://llm.example.com/v1".into(), source: EndpointSource::OmmdBaseUrl };
    let r = resolve_with(&s, &endpoint, "moda", |_| None, || None).unwrap().key.unwrap();
    assert_eq!(r.value, "model-key");
}

/// `OPENAI_API_KEY` 永遠不是 `moda` 的金鑰來源：`moda` 的候選清單只包含
/// `OMMD_*`、`ANTHROPIC_*`、`MODA_API_KEY`，絕不含 `OPENAI_API_KEY`（PM 裁決第 7 處，
/// AC-323-41）。未定義 `openai` 供應商時，`openai/x` 照現行方式送 `moda`，且請求
/// 不含該金鑰。此處以結構斷言驗證，不依賴行程環境變數。
#[test]
fn openai_api_key_is_not_used_for_moda() {
    let s = Settings::default();
    let endpoint = Endpoint { url: "https://llm.example.com/v1".into(), source: EndpointSource::OmmdBaseUrl };
    let decision: Decision = resolve_with(&s, &endpoint, "moda", |_| None, || None).unwrap();
    // OPENAI_API_KEY 永遠不會被選為 `moda` 的金鑰來源。
    assert!(!matches!(
        decision.key.as_ref().map(|k| &k.source),
        Some(KeySource::Env(v)) if v == "OPENAI_API_KEY"
    ));
}

/// 未定義的供應商名稱不會把該供應商的金鑰（env）帶進預設供應商的請求。
#[test]
fn undefined_provider_env_keys_are_not_used() {
    let mut s = Settings::default();
    s.providers.insert(
        "openai".into(),
        ProviderSettings { env: vec!["OPENAI_API_KEY".into()], ..Default::default() },
    );
    // `openai` 雖寫了 env，但 provider 參數是 `moda`（未定義時回退），不會讀 openai 的 env。
    let endpoint = Endpoint { url: "https://llm.example.com/v1".into(), source: EndpointSource::OmmdBaseUrl };
    let decision = resolve_with(&s, &endpoint, "moda", |_| None, || None).unwrap();
    assert_eq!(decision.key, None);
}

#[test]
fn a_half_written_store_is_read_again() {
    for (reads, want) in [(["{\"a\"", "{\"a\":1}"], "{\"a\":1}"), (["{\"a\"", "{\"b\""], "{\"b\""), (["{}", "{\"x\":1}"], "{}")] {
        let mut reads = reads.into_iter();
        let got = read_complete(|| Ok(reads.next().expect("最多讀兩次").to_string())).unwrap();
        assert_eq!(got, want);
    }
}
