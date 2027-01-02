//! REQ-221 FR-221-08 優先順序單元測試（不讀真實憑證檔；憑證庫以閉包注入）。
use super::*;
use crate::settings::EndpointSource;
use crate::settings::provider::definition::ProviderSettings as ProviderSettings;
use crate::api_key_helper::ApiKeyHelper;
use std::fs;
use std::sync::Arc;
use std::thread;

fn store_with(key: &'static str) -> impl FnOnce(&str) -> Option<(String, String)> {
    move |p: &str| (p == DEFAULT_PROVIDER).then(|| (key.to_string(), "ApiKey".to_string()))
}

/// 端點固定為 `OMMD_BASE_URL`；端點與金鑰的搭配在 `key_policy/tests.rs` 測試。
fn resolve(s: &Settings, store: impl FnOnce(&str) -> Option<(String, String)>) -> ResolvedKey {
    let endpoint = Endpoint { url: "https://llm.example.com".into(), source: EndpointSource::OmmdBaseUrl };
    resolve_with(s, &endpoint, "moda", store, || None, true).unwrap().key.unwrap()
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
    let r = resolve_with(&s, &endpoint, "openai", |_| None, || None, true).unwrap().key.unwrap();
    assert_eq!(r.value, "openai-key");
    assert_eq!(r.source, KeySource::ProviderConfig);
}

/// 預設供應商（moda）保留 `model.api_key` 相容行為。
#[test]
fn moda_provider_uses_model_api_key_fallback() {
    let mut s = Settings::default();
    s.model.api_key = "model-key".into();
    let endpoint = Endpoint { url: "https://llm.example.com/v1".into(), source: EndpointSource::OmmdBaseUrl };
    let r = resolve_with(&s, &endpoint, "moda", |_| None, || None, true).unwrap().key.unwrap();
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
    let decision: Decision = resolve_with(&s, &endpoint, "moda", |_| None, || None, true).unwrap();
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
    let decision = resolve_with(&s, &endpoint, "moda", |_| None, || None, true).unwrap();
    assert_eq!(decision.key, None);
}

fn env_key_vars_cleared() {
    // set_var 會影響整行程，僅在 --lib 獨立行程內使用；安全地將金鑰變數設為空字串，non_empty 會視為未設定。
    for v in ["OMMD_AUTH_TOKEN", "OMMD_API_KEY", "ANTHROPIC_AUTH_TOKEN", "ANTHROPIC_API_KEY", "MODA_API_KEY"] {
        unsafe { std::env::set_var(v, ""); }
    }
}

fn default_endpoint() -> Endpoint {
    Endpoint { url: "http://127.0.0.1:4000".into(), source: EndpointSource::Default }
}

fn helper_settings(source_layer: &str, cmd: &str) -> (Settings, Arc<ApiKeyHelper>) {
    let runner = Arc::new(ApiKeyHelper::new(Some(cmd.to_string()), 60_000, Some(source_layer)));
    let mut s = Settings::default();
    s.api_key_helper = Some(cmd.to_string());
    s.api_key_helper_source = Some(source_layer.to_string());
    s.api_key_helper_runner = Some(runner.clone());
    (s, runner)
}

#[test]
fn sa181_resolve_helper_runs_once() {
    env_key_vars_cleared();
    let dir = std::env::temp_dir().join(format!("sa181-lib-{:?}", std::thread::current().id()));
    let _ = fs::create_dir_all(&dir);
    let counter = dir.join("counter");
    let _ = fs::remove_file(&counter);
    let cmd = format!(r#"echo x >> "{}"; echo tok"#, counter.display());
    let (s, _runner) = helper_settings("user", &cmd);
    let endpoint = default_endpoint();
    let r1 = resolve_with(&s, &endpoint, "moda", |_| None, || None, true).unwrap().key.unwrap();
    let r2 = resolve_with(&s, &endpoint, "moda", |_| None, || None, true).unwrap().key.unwrap();
    assert_eq!(r1.value, "tok");
    assert_eq!(r2.value, "tok");
    assert_eq!(r1.source, KeySource::Env("apiKeyHelper".to_string()));
    let n = fs::read_to_string(&counter).unwrap().trim_end().chars().count();
    assert_eq!(n, 1, "helper must run exactly once within TTL");
}

#[test]
fn sa181_resolve_helper_anthropic_config_key_skips_helper() {
    env_key_vars_cleared();
    let dir = std::env::temp_dir().join(format!("sa181-lib-{:?}", std::thread::current().id()));
    let _ = fs::create_dir_all(&dir);
    let counter = dir.join("counter");
    let _ = fs::remove_file(&counter);
    let cmd = format!(r#"echo x >> "{}"; echo tok"#, counter.display());
    let mut s = helper_settings("user", &cmd).0;
    s.model.api_key = "k1".into();
    let endpoint = default_endpoint();
    let r = resolve_with(&s, &endpoint, "moda", |_| None, || None, true).unwrap().key.unwrap();
    assert_eq!(r.value, "k1");
    assert!(!counter.exists(), "helper must not run when a higher-priority key exists");
}

#[test]
fn sa181_resolve_helper_failure_no_fallback() {
    env_key_vars_cleared();
    let dir = std::env::temp_dir().join(format!("sa181-lib-{:?}", std::thread::current().id()));
    let _ = fs::create_dir_all(&dir);
    let counter = dir.join("counter");
    let _ = fs::remove_file(&counter);
    let cmd = format!(r#"echo x >> "{}"; exit 1"#, counter.display());
    let (s, _runner) = helper_settings("user", &cmd);
    let endpoint = default_endpoint();
    let err = resolve_with(&s, &endpoint, "moda", |_| None, || None, true).unwrap_err();
    assert!(err.to_string().contains("apiKeyHelper"), "錯誤應含 apiKeyHelper：{err}");
    assert!(counter.exists(), "helper must have run (even though it failed)");
}

#[test]
fn sa181_resolve_project_layer_helper_not_run() {
    env_key_vars_cleared();
    let dir = std::env::temp_dir().join(format!("sa181-lib-{:?}", std::thread::current().id()));
    let _ = fs::create_dir_all(&dir);
    let counter = dir.join("counter");
    let _ = fs::remove_file(&counter);
    let cmd = format!(r#"echo x >> "{}"; echo tok"#, counter.display());
    let (s, _runner) = helper_settings("project", &cmd);
    let endpoint = default_endpoint();
    let decision = resolve_with(&s, &endpoint, "moda", |_| None, || None, true).unwrap();
    assert_eq!(decision.key, None, "project-scoped helper must not run and no fallback key");
    assert!(!counter.exists(), "project-scoped helper must not run");
}

/// NFR-181-04：非預設供應商 env 設 `MODA_API_KEY` 時不得誤取（舊程式段 C 不限 provider 會抓到）。
#[test]
fn non_moda_provider_ignores_moda_api_key() {
    env_key_vars_cleared();
    let before = std::env::var("MODA_API_KEY").ok();
    unsafe { std::env::set_var("MODA_API_KEY", "moda-env-key"); }
    let mut s = Settings::default(); // openai 供應商未設 apiKey
    s.providers.insert("openai".into(), ProviderSettings::default());
    let endpoint = Endpoint { url: "https://api.openai.com/v1".into(), source: EndpointSource::Settings };
    let decision = resolve_with(&s, &endpoint, "openai", |_| None, || None, true).unwrap();
    assert_eq!(decision.key, None, "非預設供應商不得退回 MODA_API_KEY");
    match before {
        Some(v) => unsafe { std::env::set_var("MODA_API_KEY", &v); },
        None => unsafe { std::env::remove_var("MODA_API_KEY"); },
    }
}

/// FR-181-08 鏈：apiKeyHelper → MODA_API_KEY → setup-token；setup-token 排在 MODA_API_KEY 之後，
/// 與 main 對 moda 供應商的既有順序一致。
#[test]
fn moda_api_key_precedes_setup_token() {
    env_key_vars_cleared();
    let before = std::env::var("MODA_API_KEY").ok();
    unsafe { std::env::set_var("MODA_API_KEY", "moda-env-key"); }
    let endpoint = Endpoint { url: "https://llm.example.com".into(), source: EndpointSource::OmmdBaseUrl };
    let r = resolve_with(&Settings::default(), &endpoint, "moda", |_| None, || Some("setup-key".into()), true)
        .unwrap()
        .key
        .unwrap();
    assert_eq!(r.value, "moda-env-key");
    assert_eq!(r.source, KeySource::Env("MODA_API_KEY".to_string()), "MODA_API_KEY 必須排在 setup-token 之前");
    match before {
        Some(v) => unsafe { std::env::set_var("MODA_API_KEY", &v); },
        None => unsafe { std::env::remove_var("MODA_API_KEY"); },
    }
}

#[test]
fn a_half_written_store_is_read_again() {
    for (reads, want) in [(["{\"a\"", "{\"a\":1}"], "{\"a\":1}"), (["{\"a\"", "{\"b\""], "{\"b\""), (["{}", "{\"x\":1}"], "{}")] {
        let mut reads = reads.into_iter();
        let got = read_complete(|| Ok(reads.next().expect("最多讀兩次").to_string())).unwrap();
        assert_eq!(got, want);
    }
}
