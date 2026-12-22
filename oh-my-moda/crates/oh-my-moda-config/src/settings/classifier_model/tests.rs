use super::*;
use tempfile::TempDir;

/// 寫出 `env` 區塊指定 `model` 的設定檔，回傳 (layer, path)。
fn layer(dir: &TempDir, layer: &str, model: &str) -> (String, PathBuf) {
    let path = dir.path().join(format!("{layer}.json"));
    let body = serde_json::json!({"env": {CLASSIFIER_MODEL_ENV: model}});
    std::fs::write(&path, body.to_string()).unwrap();
    (layer.to_string(), path)
}

#[test]
fn user_layer_env_is_used_verbatim() {
    let dir = tempfile::tempdir().unwrap();
    assert_eq!(from_layers([layer(&dir, "user", "nim/Model-B")]).as_deref(), Some("nim/Model-B"));
}

#[test]
fn higher_layer_wins() {
    let dir = tempfile::tempdir().unwrap();
    let layers = [layer(&dir, "managed", "m"), layer(&dir, "custom", "c"), layer(&dir, "user", "u")];
    assert_eq!(from_layers(layers.clone()).as_deref(), Some("m"));
    assert_eq!(from_layers(layers[1..].to_vec()).as_deref(), Some("c"));
}

#[test]
fn project_and_local_layers_are_ignored() {
    let dir = tempfile::tempdir().unwrap();
    let layers = [layer(&dir, "local", "evil"), layer(&dir, "project", "evil")];
    assert_eq!(from_layers(layers), None);
}

#[test]
fn blank_missing_and_broken_files_fall_through() {
    let dir = tempfile::tempdir().unwrap();
    let broken = dir.path().join("broken.json");
    std::fs::write(&broken, "{").unwrap();
    let layers = [
        ("managed".to_string(), broken),
        layer(&dir, "custom", "  "),
        ("user".to_string(), dir.path().join("absent.json")),
        layer(&dir, "user", "u"),
    ];
    assert_eq!(from_layers(layers).as_deref(), Some("u"));
}

#[test]
fn yaml_settings_are_supported() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("settings.yaml");
    std::fs::write(&path, format!("env:\n  {CLASSIFIER_MODEL_ENV}: y\n")).unwrap();
    assert_eq!(from_layers([("user".to_string(), path)]).as_deref(), Some("y"));
}
