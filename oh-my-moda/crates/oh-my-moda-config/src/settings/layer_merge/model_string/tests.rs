use super::super::{merge_paths, Origin};
use crate::settings::Settings;
use serde_json::{json, Value};

/// 高→低寫入各層並合併。
fn merge(files: &[(&str, Value)]) -> Settings {
    let dir = tempfile::tempdir().unwrap();
    let candidates = files
        .iter()
        .map(|(layer, value)| {
            let path = dir.path().join(format!("{layer}.json"));
            std::fs::write(&path, value.to_string()).unwrap();
            (layer.to_string(), path)
        })
        .collect();
    let (layer, _, _) = merge_paths(candidates, &mut Vec::new(), &mut Vec::new());
    layer.expect("至少一層").2
}

/// 物件形式；三個值都帶層的名稱。
fn object(layer: &str) -> Value {
    json!({"model": {"name": format!("{layer}-model"), "endpoint": format!("http://{layer}"), "api_key": format!("{layer}-key")}})
}

fn layer(origin: &Option<Origin>) -> Option<&str> {
    origin.as_ref().map(|o| o.layer.as_str())
}

/// (名稱, 端點, 金鑰, 是否為字串寫法, 端點來源, 金鑰來源)
fn summary(s: &Settings) -> (&str, &str, &str, bool, Option<&str>, Option<&str>) {
    let (m, o) = (&s.model, &s.model_origins);
    (&m.name, &m.endpoint, &m.api_key, m.from_bare_string, layer(&o.endpoint), layer(&o.api_key))
}

/// #1、#2、#3：各層的字串只換名稱；別名仍視為字串寫法。
#[test]
fn string_over_object_only_changes_the_name() {
    for (layer, name) in [("project", "x"), ("project", "opus"), ("local", "x"), ("custom", "x")] {
        let s = merge(&[(layer, json!({ "model": name })), ("user", object("user"))]);
        assert_eq!(summary(&s), (name, "http://user", "user-key", true, Some("user"), Some("user")), "{layer} {name}");
    }
}

/// #4：更高層的物件決定全部三個值。
#[test]
fn object_over_string_over_object() {
    let s = merge(&[("local", object("local")), ("project", json!({"model": "x"})), ("user", object("user"))]);
    assert_eq!(summary(&s), ("local-model", "http://local", "local-key", false, Some("local"), Some("local")));
}

/// #5
#[test]
fn object_over_string() {
    let s = merge(&[("project", object("project")), ("user", json!({"model": "x"}))]);
    assert_eq!(summary(&s), ("project-model", "http://project", "project-key", false, Some("project"), Some("project")));
}

/// #6
#[test]
fn string_over_string() {
    let s = merge(&[("project", json!({"model": "x"})), ("user", json!({"model": "y"}))]);
    assert_eq!(summary(&s), ("x", "", "", true, None, None));
}

/// 較高層沒有寫 `model`，或寫法無效時，不影響低層的判定。
#[test]
fn layers_without_a_valid_model_change_nothing() {
    for top in [json!({"permissions": {}}), json!({"model": 5})] {
        let s = merge(&[("local", top.clone()), ("project", json!({"model": "opus"})), ("user", object("user"))]);
        assert_eq!(summary(&s), ("opus", "http://user", "user-key", true, Some("user"), Some("user")), "{top}");
        let s = merge(&[("local", top), ("user", object("user"))]);
        assert!(!s.model.from_bare_string);
    }
}
