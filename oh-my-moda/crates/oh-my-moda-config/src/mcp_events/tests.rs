use super::*;
use serde_json::json;

fn layer(name: &str, v: serde_json::Value) -> (String, serde_json::Value) {
    (name.to_string(), v)
}

#[test]
fn default_is_off() {
    assert!(!enabled_from_layers(&[]));
    assert!(!enabled_from_layers(&[layer("user", json!({"model": "x"}))]));
    assert!(!enabled_from_layers(&[layer("user", json!({"mcpEventSubscriptions": "yes"}))]));
}

#[test]
fn first_layer_with_the_key_wins() {
    assert!(enabled_from_layers(&[layer("user", json!({"mcpEventSubscriptions": true}))]));
    let layers = [
        layer("project", json!({"mcpEventSubscriptions": false})),
        layer("user", json!({"mcpEventSubscriptions": true})),
    ];
    assert!(!enabled_from_layers(&layers));
}

#[test]
fn managed_layer_overrides() {
    let layers = [
        layer("project", json!({"mcpEventSubscriptions": true})),
        layer("managed", json!({"mcpEventSubscriptions": false})),
    ];
    assert!(!enabled_from_layers(&layers));
}

// --- 新增：enabled_source 純函式測試（不碰行程環境變數）---

#[test]
fn nothing_configured_is_off() {
    let layers: [(String, serde_json::Value); 0] = [];
    assert_eq!(enabled_source(None, &layers), EnabledSource::Off);
}

#[test]
fn env_unset_legacy_true_is_legacy_key() {
    let layers = [layer("user", json!({"mcpEventSubscriptions": true}))];
    assert_eq!(
        enabled_source(None, &layers),
        EnabledSource::LegacyKey
    );
}

#[test]
fn env_unset_legacy_false_is_off() {
    let layers = [layer("user", json!({"mcpEventSubscriptions": false}))];
    assert_eq!(enabled_source(None, &layers), EnabledSource::Off);
}

#[test]
fn env_unset_legacy_non_bool_is_off() {
    let layers = [layer("user", json!({"mcpEventSubscriptions": "yes"}))];
    assert_eq!(enabled_source(None, &layers), EnabledSource::Off);
}

#[test]
fn env_empty_string_falls_through_to_legacy_key() {
    let layers = [layer("user", json!({"mcpEventSubscriptions": true}))];
    assert_eq!(
        enabled_source(Some(""), &layers),
        EnabledSource::LegacyKey
    );
}

#[test]
fn env_whitespace_falls_through_to_legacy_key() {
    let layers = [layer("user", json!({"mcpEventSubscriptions": true}))];
    assert_eq!(
        enabled_source(Some("  \t  "), &layers),
        EnabledSource::LegacyKey
    );
}

#[test]
fn env_1_enabled() {
    let layers = [layer("user", json!({"mcpEventSubscriptions": true}))];
    assert_eq!(enabled_source(Some("1"), &layers), EnabledSource::Env);
}

#[test]
fn env_1_with_spaces_enabled() {
    let layers = [layer("user", json!({"mcpEventSubscriptions": true}))];
    assert_eq!(enabled_source(Some(" 1 "), &layers), EnabledSource::Env);
}

#[test]
fn env_0_off_ignores_legacy_key_true() {
    let layers = [layer("user", json!({"mcpEventSubscriptions": true}))];
    assert_eq!(enabled_source(Some("0"), &layers), EnabledSource::Off);
}

#[test]
fn env_true_off_ignores_legacy_key_true() {
    let layers = [layer("user", json!({"mcpEventSubscriptions": true}))];
    assert_eq!(enabled_source(Some("true"), &layers), EnabledSource::Off);
}

#[test]
fn env_other_off_ignores_legacy_key_true() {
    let layers = [layer("user", json!({"mcpEventSubscriptions": true}))];
    assert_eq!(enabled_source(Some("2"), &layers), EnabledSource::Off);
}

#[test]
fn managed_legacy_overrides_project_legacy() {
    let layers = [
        layer("project", json!({"mcpEventSubscriptions": true})),
        layer("managed", json!({"mcpEventSubscriptions": false})),
    ];
    assert_eq!(enabled_source(None, &layers), EnabledSource::Off);
}
