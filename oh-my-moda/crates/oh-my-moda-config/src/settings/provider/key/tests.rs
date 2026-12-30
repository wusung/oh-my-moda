//! FR-323-12、13：金鑰順序與沒有金鑰時的處理。憑證庫與環境變數都由參數提供。

use crate::credentials::KeySource;
use crate::settings::{ProviderSettings, Settings};

const REMOTE: &str = "https://acme.test/v1";

/// `acme` 以外的金鑰都設了假值，任何情況都不得被採用。
fn settings(base_url: &str, api_key: &str, env: &[&str]) -> Settings {
    let mut s = Settings::default();
    s.model.api_key = "FAKE-MODEL-KEY".into();
    s.providers.insert("moda".into(), ProviderSettings { api_key: "FAKE-MODA-KEY".into(), ..Default::default() });
    let env = env.iter().map(|name| name.to_string()).collect();
    s.providers.insert("acme".into(), ProviderSettings { api_key: api_key.into(), base_url: base_url.into(), env, ..Default::default() });
    s
}

/// 只有 `acme` 有憑證。
fn store(id: &str) -> Option<(String, String)> {
    (id == "acme").then(|| ("FAKE-STORE".to_string(), "ApiKey".to_string()))
}

/// `EMPTY` 沒有值，其餘變數的值為 `FAKE-<名稱>`。
fn env(name: &str) -> Option<String> {
    (name != "EMPTY").then(|| format!("FAKE-{name}"))
}

#[test]
fn sources_are_tried_in_order() {
    let names = ["EMPTY", "ACME_KEY", "ACME_OTHER"];
    let configured = settings(REMOTE, "FAKE-CONFIG", &names).provider_key_with("acme", store, env);
    assert_eq!(configured, Ok(Some(("FAKE-CONFIG".into(), KeySource::ProviderConfig))));
    let s = settings(REMOTE, "", &names);
    let method = "ApiKey".to_string();
    assert_eq!(s.provider_key_with("acme", store, env), Ok(Some(("FAKE-STORE".into(), KeySource::CredentialStore { method }))));
    let from_env = Ok(Some(("FAKE-ACME_KEY".into(), KeySource::Env("ACME_KEY".into()))));
    assert_eq!(s.provider_key_with("acme", |_| None, env), from_env);
}

/// 使用者自己列出的變數照用，即使名稱屬於 moda 或 Anthropic。
#[test]
fn listed_variables_are_used_whatever_their_name() {
    for name in ["ANTHROPIC_API_KEY", "MODA_API_KEY"] {
        let found = settings(REMOTE, "", &[name]).provider_key_with("acme", |_| None, env).unwrap().unwrap();
        assert_eq!(found, (format!("FAKE-{name}"), KeySource::Env(name.into())));
    }
}

#[test]
fn without_env_no_key_is_sent() {
    assert_eq!(settings(REMOTE, "", &[]).provider_key_with("acme", |_| None, env), Ok(None));
}

#[test]
fn empty_variables_are_an_error_except_on_this_machine() {
    let err = settings(REMOTE, "", &["EMPTY", "EMPTY"]).provider_key_with("acme", |_| None, env).unwrap_err();
    assert!(err.contains("provider 'acme'") && err.contains("set EMPTY or EMPTY"), "{err}");
    for local in ["http://localhost:1/v1", "http://127.0.0.2:1/v1", "http://[::1]:1/v1"] {
        assert_eq!(settings(local, "", &["EMPTY"]).provider_key_with("acme", |_| None, env), Ok(None), "{local}");
    }
}

#[test]
fn moda_and_unknown_ids_are_rejected() {
    for id in ["moda", "other"] {
        assert!(settings(REMOTE, "", &[]).provider_key_with(id, store, env).is_err(), "{id}");
    }
}
