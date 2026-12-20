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
