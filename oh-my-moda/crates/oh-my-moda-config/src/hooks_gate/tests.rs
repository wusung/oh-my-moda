use super::*;
use serde_json::json;

fn layer(name: &str, v: serde_json::Value) -> (String, serde_json::Value) {
    (name.to_string(), v)
}

#[test]
fn default_is_open() {
    let gate = HooksGate::from_layers(&[layer("user", json!({"model": "x"}))]);
    assert_eq!(gate, HooksGate::default());
    assert!(gate.session_hooks_blocked().is_none());
}

#[test]
fn disable_all_hooks_in_any_layer_blocks() {
    let gate = HooksGate::from_layers(&[layer("project", json!({"disableAllHooks": true}))]);
    assert!(gate.disable_all_hooks);
    assert!(gate.session_hooks_blocked().unwrap().contains("disableAllHooks"));
}

#[test]
fn allow_managed_hooks_only_counts_only_from_managed_layer() {
    let user = HooksGate::from_layers(&[layer("user", json!({"allowManagedHooksOnly": true}))]);
    assert!(user.session_hooks_blocked().is_none());
    let managed = HooksGate::from_layers(&[layer("managed", json!({"allowManagedHooksOnly": true}))]);
    assert!(managed.session_hooks_blocked().unwrap().contains("allowManagedHooksOnly"));
}

#[test]
fn read_value_parses_json_and_yaml() {
    let dir = tempfile::tempdir().unwrap();
    let j = dir.path().join("s.json");
    std::fs::write(&j, r#"{"disableAllHooks": true}"#).unwrap();
    assert_eq!(read_value(&j).unwrap()["disableAllHooks"], json!(true));
    let y = dir.path().join("s.yaml");
    std::fs::write(&y, "disableAllHooks: true\n").unwrap();
    assert_eq!(read_value(&y).unwrap()["disableAllHooks"], json!(true));
    assert!(read_value(&dir.path().join("missing.json")).is_none());
}
