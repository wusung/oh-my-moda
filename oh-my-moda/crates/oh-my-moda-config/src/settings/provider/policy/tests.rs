//! FR-323-24/26/27：模型允許性與 fallback 鏈過濾（自訂供應商感知）。

use crate::model_policy::{MatchMode, ModelPolicy};
use crate::settings::provider::ProviderSettings;
use crate::settings::Settings;

fn settings_with_policy(available: Option<Vec<&str>>, denied: Vec<&str>) -> Settings {
    let mut s = Settings::default();
    s.model_policy = ModelPolicy {
        available: available.map(|v| v.into_iter().map(String::from).collect()),
        denied: denied.into_iter().map(String::from).collect(),
        match_mode: MatchMode::Prefix,
        enforce: false,
    };
    s
}

fn with_acme(mut s: Settings) -> Settings {
    s.providers.insert("acme".to_string(), ProviderSettings::default());
    s
}

#[test]
fn sa365_model_allowed_custom_provider() {
    // available: ["opus"] 不允許 acme/m1、acme/claude-opus-5（opus 家族條目無前綴不算）
    let s = with_acme(settings_with_policy(Some(vec!["opus"]), vec![]));
    assert!(!s.model_allowed("acme/m1"));
    assert!(!s.model_allowed("acme/claude-opus-5"));

    // available: ["acme/m1"] 允許 acme/m1、不允許 acme/x
    let s = with_acme(settings_with_policy(Some(vec!["acme/m1"]), vec![]));
    assert!(s.model_allowed("acme/m1"));
    assert!(!s.model_allowed("acme/x"));

    // available: ["m1"] 不允許 acme/m1（m1 無供應商前綴不算）
    let s = with_acme(settings_with_policy(Some(vec!["m1"]), vec![]));
    assert!(!s.model_allowed("acme/m1"));

    // denied: ["m1"] 與 denied: ["acme/m1"] 都擋 acme/m1
    let s = with_acme(settings_with_policy(None, vec!["m1"]));
    assert!(!s.model_allowed("acme/m1"));
    let s = with_acme(settings_with_policy(None, vec!["acme/m1"]));
    assert!(!s.model_allowed("acme/m1"));
}

#[test]
fn sa365_model_allowed_control_without_custom_provider() {
    // 沒有定義 acme 時，結果與修改前相同（等於 model_policy.is_allowed(model)）。
    for (available, denied) in [
        (Some(vec!["opus"]), vec![]),
        (Some(vec!["m1"]), vec![]),
        (None, vec!["m1"]),
    ] {
        let mut base = Settings::default();
        base.model_policy = ModelPolicy {
            available: available.clone().map(|v| v.into_iter().map(String::from).collect()),
            denied: denied.iter().copied().map(String::from).collect(),
            match_mode: MatchMode::Prefix,
            enforce: false,
        };
        let s = base.clone();
        assert_eq!(
            s.model_allowed("acme/m1"),
            base.model_policy.is_allowed("acme/m1"),
            "available={:?} denied={:?}",
            available,
            denied
        );
    }
}

#[test]
fn sa365_filter_fallbacks() {
    let s = with_acme(settings_with_policy(Some(vec!["a", "b"]), vec![]));
    let (kept, removed) = s.filter_fallbacks(&["a".to_string(), "b".to_string(), "c".to_string()]);
    assert_eq!(kept, vec!["a".to_string(), "b".to_string()]);
    assert_eq!(removed, 1);
    let (kept, removed) = s.filter_fallbacks(&["x".to_string()]);
    assert!(kept.is_empty());
    assert_eq!(removed, 1);
}

/// 自訂供應商的鏈：availableModels: ["opus", "acme/m1"] → acme/m1 保留、acme/claude-opus-5 移除。
#[test]
fn sa365_filter_fallbacks_custom_provider() {
    let s = with_acme(settings_with_policy(Some(vec!["opus", "acme/m1"]), vec![]));
    let (kept, removed) = s.filter_fallbacks(&["acme/m1".to_string(), "acme/claude-opus-5".to_string()]);
    assert_eq!(kept, vec!["acme/m1".to_string()]);
    assert_eq!(removed, 1);
}
