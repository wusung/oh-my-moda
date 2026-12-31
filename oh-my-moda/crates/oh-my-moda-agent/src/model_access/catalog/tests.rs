//! 單元測試：`catalog` 的 `models` 與 `check`（REQ-323 FR-323-10、11、40）。
//!
//! 不連線實際服務：無金鑰時 `provider_key` 回錯，`models` 與 `check` 均在查詢前短路。

use oh_my_moda_config::settings::{ProviderRef, Settings};
use serde_json::json;

fn acme_settings() -> Settings {
    serde_json::from_value::<Settings>(json!({
        "providers": {
            "acme": {
                "baseURL": "https://acme.example.com/v1",
                "env": ["ACME_API_KEY"],
                "models": {
                    "m1": {}
                }
            }
        }
    }))
    .unwrap()
}

fn target(id: &str, model: &str) -> ProviderRef {
    ProviderRef {
        provider: id.to_string(),
        model: model.to_string(),
        endpoint: None,
    }
}

#[tokio::test]
async fn models_no_key_returns_static_keys_with_key_error() {
    let s = acme_settings();
    let (list, reason) = super::models(&s, "acme").await;
    assert_eq!(list, vec!["acme/m1"]);
    let reason = reason.expect("應有金鑰錯誤");
    assert!(reason.contains("no API key for provider 'acme'"));
}

#[tokio::test]
async fn check_model_in_models_is_ok_without_request() {
    let s = acme_settings();
    assert!(super::check(&s, &target("acme", "m1")).await.is_ok());
}

#[tokio::test]
async fn check_model_not_in_models_returns_key_error_not_availability() {
    let s = acme_settings();
    let err = super::check(&s, &target("acme", "m2")).await.unwrap_err();
    assert!(!err.contains("is not available"));
    assert!(err.contains("no API key for provider 'acme'"));
}

#[tokio::test]
async fn disabled_provider_models_empty_with_reason() {
    let mut s = acme_settings();
    s.providers_disabled.insert("acme".to_string(), "維護中".to_string());
    let (list, reason) = super::models(&s, "acme").await;
    assert!(list.is_empty());
    assert_eq!(reason.as_deref(), Some("維護中"));
}
