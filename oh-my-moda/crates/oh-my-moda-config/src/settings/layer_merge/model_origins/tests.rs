use super::super::{merge_paths, overlay_managed, read_managed};
use super::*;
use serde_json::json;

/// 高→低寫入各層並合併，回傳 (暫存目錄, 來源)。
fn origins(files: &[(&str, &str, Value)]) -> (tempfile::TempDir, ModelOrigins) {
    let dir = tempfile::tempdir().unwrap();
    let candidates = files
        .iter()
        .map(|(layer, name, value)| {
            let path = dir.path().join(name);
            std::fs::write(&path, value.to_string()).unwrap();
            (layer.to_string(), path)
        })
        .collect();
    let (layer, _, _) = merge_paths(candidates, &mut Vec::new(), &mut Vec::new());
    (dir, layer.expect("至少一層").2.model_origins)
}

fn model(endpoint: &str, api_key: &str) -> Value {
    json!({"model": {"name": "m", "endpoint": endpoint, "api_key": api_key}})
}

fn summary(origin: &Option<Origin>) -> Option<(&str, &str, bool)> {
    let o = origin.as_ref()?;
    Some((o.layer.as_str(), o.path.file_name()?.to_str()?, o.project))
}

#[test]
fn each_key_keeps_its_own_origin() {
    let provider = json!({"providers": {"moda": {"apiKey": "fake"}}});
    let (_d, o) = origins(&[
        ("local", "l.json", provider),
        ("project", "p.json", model("http://p", "")),
        ("user", "u.json", model("http://u", "fake")),
    ]);
    assert_eq!(summary(&o.endpoint), Some(("project", "p.json", true)));
    assert_eq!(summary(&o.api_key), Some(("project", "p.json", true)));
    assert_eq!(summary(&o.provider_key), Some(("local", "l.json", true)));
}

/// 值相同也以實際提供的層為準。
#[test]
fn equal_values_do_not_hide_the_origin() {
    let same = model("http://same", "fake");
    let (_d, o) = origins(&[("project", "p.json", same.clone()), ("user", "u.json", same)]);
    assert_eq!(summary(&o.endpoint), Some(("project", "p.json", true)));
}

/// 較高層以字串只改名稱時，低層的 endpoint 與金鑰仍在，來源不變。
#[test]
fn bare_string_model_keeps_lower_origins() {
    let (_d, o) = origins(&[
        ("local", "l.json", json!({"model": "opus"})),
        ("project", "p.json", model("http://p", "fake")),
    ]);
    assert_eq!(summary(&o.endpoint), Some(("project", "p.json", true)));
    assert_eq!(summary(&o.api_key), Some(("project", "p.json", true)));
}

/// 解析失敗的 `model` 不生效，也不得改變來源。
#[test]
fn invalid_layer_does_not_change_origins() {
    let (_d, o) = origins(&[
        ("project", "p.json", json!({"model": {"endpoint": "http://p"}})),
        ("user", "u.json", model("http://u", "fake")),
    ]);
    assert_eq!(summary(&o.endpoint), Some(("user", "u.json", false)));
}

/// 同一個檔同時是使用者層與專案候選時算使用者層；`--settings` 指定的檔也是。
#[test]
fn user_and_custom_files_are_not_project() {
    for layer in ["user", "custom"] {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("settings.json");
        std::fs::write(&path, model("http://u", "").to_string()).unwrap();
        let mut candidates = vec![("project".to_string(), path.clone()), (layer.to_string(), path)];
        if layer == "custom" {
            candidates.reverse();
        }
        let (merged, _, _) = merge_paths(candidates, &mut Vec::new(), &mut Vec::new());
        let origins = merged.unwrap().2.model_origins;
        assert!(!origins.endpoint.unwrap().project, "{layer}");
    }
}

#[test]
fn managed_overlay_updates_only_the_keys_it_sets() {
    let dir = tempfile::tempdir().unwrap();
    let (project, managed) = (dir.path().join("p.json"), dir.path().join("managed.json"));
    std::fs::write(&project, model("http://p", "fake").to_string()).unwrap();
    let file = merge_paths(vec![("project".into(), project)], &mut Vec::new(), &mut Vec::new()).0.unwrap().2;
    let overlay = |value: Value| {
        std::fs::write(&managed, value.to_string()).unwrap();
        overlay_managed(&file, &read_managed(&managed, false, &mut Vec::new()).unwrap().settings).model_origins
    };
    let o = overlay(json!({"model": {"endpoint": "http://m"}}));
    assert_eq!(summary(&o.endpoint), Some(("managed", "managed.json", false)));
    assert_eq!(summary(&o.api_key), Some(("project", "p.json", true)));
    let o = overlay(json!({"model": {"name": "x"}}));
    assert_eq!(summary(&o.endpoint), Some(("project", "p.json", true)));
    let o = overlay(json!({"providers": {"moda": {"apiKey": "fake"}}}));
    assert_eq!(summary(&o.provider_key), Some(("managed", "managed.json", false)));
}
