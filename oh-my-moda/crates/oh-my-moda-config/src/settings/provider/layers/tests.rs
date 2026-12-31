use super::keep_default;
use serde_json::{json, Map, Value};

#[test]
fn keep_default_acme_only_removes_providers() {
    let mut obj = Map::new();
    obj.insert("providers".into(), json!({"acme": {}}));
    keep_default(&mut obj);
    assert!(!obj.contains_key("providers"));
}

#[test]
fn keep_default_empty_array_removes_providers() {
    let mut obj = Map::new();
    obj.insert("providers".into(), json!([]));
    keep_default(&mut obj);
    assert!(!obj.contains_key("providers"));
}

#[test]
fn keep_default_moda_apikey_non_string_removes_providers() {
    let mut obj = Map::new();
    obj.insert("providers".into(), json!({"moda": {"apiKey": 1}}));
    keep_default(&mut obj);
    assert!(!obj.contains_key("providers"));
}

#[test]
fn keep_default_moda_apikey_string_keeps_only_moda() {
    let mut obj = Map::new();
    obj.insert(
        "providers".into(),
        json!({"moda": {"apiKey": "k", "x": 1}, "acme": {}}),
    );
    keep_default(&mut obj);
    assert_eq!(
        obj.get("providers"),
        Some(&json!({"moda": {"apiKey": "k"}}))
    );
    assert!(!obj.get("providers").unwrap().as_object().unwrap().contains_key("acme"));
}
