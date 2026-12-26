use super::*;
use serde_json::json;
use tempfile::TempDir;

const NAME: &str = "CLAUDE_CODE_AUTO_MODE_MODEL";

/// 寫出 `env` 區段為 `env` 的設定檔，回傳 (layer, path)。
fn layer(dir: &TempDir, layer: &str, env: Value) -> (String, PathBuf) {
    let path = dir.path().join(format!("{layer}.json"));
    std::fs::write(&path, json!({ "env": env }).to_string()).unwrap();
    (layer.to_string(), path)
}

fn value(merged: &Merged, name: &str) -> Option<String> {
    merged.entries.get(name).map(|e| e.value.clone())
}

#[test]
fn values_are_used_verbatim() {
    let dir = tempfile::tempdir().unwrap();
    let env = json!({NAME: "nim/Model-B", "REF": "${HOME}/$X", "NUM": 5, "FLOAT": 1.5, "FLAG": true, "EMPTY": ""});
    let merged = Merged::from_files([layer(&dir, "user", env)]);
    let expected = [(NAME, "nim/Model-B"), ("REF", "${HOME}/$X"), ("NUM", "5"), ("FLOAT", "1.5"), ("FLAG", "true"), ("EMPTY", "")];
    for (name, text) in expected {
        assert_eq!(value(&merged, name).as_deref(), Some(text), "{name}");
    }
    assert!(merged.warnings.is_empty() && merged.blocked.is_empty());
}

#[test]
fn higher_layer_wins_per_variable() {
    let dir = tempfile::tempdir().unwrap();
    let layers = [
        layer(&dir, "managed", json!({"A": "m"})),
        layer(&dir, "custom", json!({"A": "c", "B": ""})),
        layer(&dir, "user", json!({"A": "u", "B": "u", "C": "u"})),
    ];
    let merged = Merged::from_files(layers.clone());
    assert_eq!(value(&merged, "A").as_deref(), Some("m"));
    assert_eq!(value(&merged, "B").as_deref(), Some(""), "高層的空字串也是值");
    assert_eq!(value(&merged, "C").as_deref(), Some("u"));
    assert_eq!(merged.entries["B"].file, layers[1].1);
}

#[test]
fn project_and_local_layers_are_ignored() {
    let dir = tempfile::tempdir().unwrap();
    let layers = [layer(&dir, "local", json!({NAME: "evil"})), layer(&dir, "project", json!({"X": null}))];
    let merged = Merged::from_files(layers);
    assert!(merged.entries.is_empty() && merged.warnings.is_empty());
}

#[test]
fn missing_and_broken_files_fall_through() {
    let dir = tempfile::tempdir().unwrap();
    let broken = dir.path().join("broken.json");
    std::fs::write(&broken, "{").unwrap();
    let layers = [
        ("managed".to_string(), broken),
        ("user".to_string(), dir.path().join("absent.json")),
        layer(&dir, "user", json!({NAME: "u"})),
    ];
    assert_eq!(value(&Merged::from_files(layers), NAME).as_deref(), Some("u"));
}

#[test]
fn yaml_settings_are_supported() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("settings.yaml");
    std::fs::write(&path, format!("env:\n  {NAME}: y\n")).unwrap();
    assert_eq!(value(&Merged::from_files([("user".to_string(), path)]), NAME).as_deref(), Some("y"));
}

/// 警告寫出檔案與名稱，不含值；同一個檔案的其他變數照常生效。
#[test]
fn unusable_items_are_skipped_with_a_warning() {
    let dir = tempfile::tempdir().unwrap();
    let env = json!({"N": null, "L": ["FAKE-SECRET"], "O": {"k": "FAKE-SECRET"}, "Z": "FAKE-SECRET\0", "A=B": "FAKE-SECRET", "": "x", "OK": "1"});
    let (name, path) = layer(&dir, "user", env);
    let merged = Merged::from_files([(name, path.clone())]);
    assert_eq!(merged.entries.keys().collect::<Vec<_>>(), ["OK"]);
    assert_eq!(merged.warnings.len(), 6);
    for warning in &merged.warnings {
        assert!(warning.contains(&path.display().to_string()) && !warning.contains("FAKE-SECRET"), "{warning}");
    }
    let merged = Merged::from_files([layer(&dir, "user", json!("FAKE-SECRET"))]);
    assert_eq!(merged.warnings.len(), 1);
    assert!(!merged.warnings[0].contains("FAKE-SECRET"));
}

#[test]
fn blocked_variables_are_recorded_without_values() {
    let dir = tempfile::tempdir().unwrap();
    let env = json!({"OMMD_TRUST_WORKSPACE": "FAKE-1", "OMD_SETTINGS_FILE": "FAKE-1", "CLAUDE_CODE_REMOTE": "FAKE-1", "OMMD_OTHER": "ok"});
    let merged = Merged::from_files([layer(&dir, "managed", env)]);
    assert_eq!(merged.entries.keys().collect::<Vec<_>>(), ["OMMD_OTHER"]);
    assert_eq!(merged.blocked.len(), 3);
    assert!(merged.warnings.is_empty() && !merged.blocked.iter().any(|line| line.contains("FAKE-1")));
}

/// REQ-050 FR-050-01：設定檔的 env 不能啟用受限模式（`OMMD_RESTRICTED`、`CLAUDE_CODE_RESTRICTED`）。
#[test]
fn restricted_variables_are_blocked_from_settings_env() {
    let dir = tempfile::tempdir().unwrap();
    let env = json!({"OMMD_RESTRICTED": "1", "CLAUDE_CODE_RESTRICTED": "1"});
    let merged = Merged::from_files([layer(&dir, "user", env)]);
    assert!(merged.entries.is_empty());
    assert_eq!(merged.blocked.len(), 2);
}

#[test]
fn managed_can_only_turn_code_mode_off() {
    let dir = tempfile::tempdir().unwrap();
    const CODE_MODE: &str = "CLAUDE_CODE_EXPERIMENTAL_CODE_MODE";
    for (name, text, used) in [("managed", "1", false), ("managed", "0", true), ("user", "1", true)] {
        let merged = Merged::from_files([layer(&dir, name, json!({CODE_MODE: text}))]);
        assert_eq!(value(&merged, CODE_MODE).is_some(), used, "{name} {text}");
    }
}
