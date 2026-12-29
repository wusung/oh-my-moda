use super::super::keep_lower_fields;
use serde_json::{json, Map, Value};

#[test]
fn lower_object_upper_bare_rewrites_name_only() {
    let mut merged = Map::new();
    let mut layer = Map::new();
    layer.insert("model".to_string(), json!("x"));
    assert_eq!(keep_lower_fields(&merged, &mut layer), Some(true));
    assert_eq!(layer.get("model"), Some(&json!({ "name": "x" })));
}

#[test]
fn lower_string_upper_bare_stays_string() {
    let mut merged = Map::new();
    merged.insert("model".to_string(), json!("a"));
    let mut layer = Map::new();
    layer.insert("model".to_string(), json!("x"));
    assert_eq!(keep_lower_fields(&merged, &mut layer), Some(true));
    assert_eq!(layer.get("model"), Some(&json!("x")));
}

#[test]
fn no_lower_model_upper_bare_stays_string() {
    let mut merged = Map::new();
    let mut layer = Map::new();
    layer.insert("model".to_string(), json!("x"));
    assert_eq!(keep_lower_fields(&merged, &mut layer), Some(true));
    assert_eq!(layer.get("model"), Some(&json!("x")));
}

#[test]
fn lower_object_upper_object_unchanged() {
    let mut merged = Map::new();
    merged.insert("model".to_string(), json!({ "name": "m" }));
    let mut layer = Map::new();
    layer.insert("model".to_string(), json!({ "name": "x" }));
    assert_eq!(keep_lower_fields(&merged, &mut layer), Some(false));
    assert_eq!(layer.get("model"), Some(&json!({ "name": "x" })));
}

#[test]
fn lower_object_upper_missing_model_returns_none() {
    let mut merged = Map::new();
    merged.insert("model".to_string(), json!({ "name": "m" }));
    let mut layer = Map::new();
    assert_eq!(keep_lower_fields(&merged, &mut layer), None);
    assert!(!layer.contains_key("model"));
}
