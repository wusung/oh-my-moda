use super::*;
use std::fs;

fn temp_path(suffix: &str) -> PathBuf {
    std::env::temp_dir()
        .join(format!("ommd-keybindings-test-{}-{}", std::process::id(), suffix))
}

#[test]
fn default_template_is_valid_settings() {
    let settings: KeybindingsSettings =
        serde_json::from_str(DEFAULT_TEMPLATE).expect("default template must parse");
    assert_eq!(settings.bindings.len(), 2);
    assert_eq!(settings.bindings[0].context, "Chat");
}

#[test]
fn load_and_report_collects_warnings_and_entries() {
    let path = temp_path("report.json");
    fs::write(
        &path,
        r#"{
        "bindings": [
            { "context": "Chat", "bindings": { "ctrl+c": "chat:submit", "ctrl+e": "chat:externalEditor" } },
            { "context": "Ctx", "bindings": { "ctrl+x": "app:toggleTodos" } },
            { "context": "Chat", "bindings": { "ctrl+e": "app:toggleTodos", "ctrl+s": null } }
        ]
    }"#,
    )
    .unwrap();
    let report = load_and_report(&path).expect("settings with warnings must still load");
    // ctrl+e 在兩個 Chat 區塊出現：第二次為重複綁定警告。
    assert!(report
        .warnings
        .iter()
        .any(|w| w.contains("重複") || w.contains("duplicate")),
        "duplicate warning required: {:?}",
        report.warnings
    );
    assert!(report.warnings.iter().any(|w| w.contains("保留鍵") || w.contains("ctrl+c")));
    assert!(report.warnings.iter().any(|w| w.contains("Ctx")));
    // 保留鍵 ctrl+c 不得入索引（AC-078-04，僅留警告）；Chat 實際索引：ctrl+e（最後一次）、ctrl+s(null) → 2。
    assert_eq!(report.binding_count, 2, "binding count mismatch: {report:?}");
    assert!(
        report.entries.iter().all(|(_, chord, _)| chord.as_str() != "ctrl+c"),
        "reserved key must not be indexed: {report:?}"
    );
    let _ = fs::remove_file(&path);
}

#[test]
fn load_and_report_clean_file_has_no_warnings() {
    let path = temp_path("clean.json");
    fs::write(
        &path,
        r#"{ "bindings": [{ "context": "Global", "bindings": { "ctrl+o": "command:compact" } }] }"#,
    )
    .unwrap();
    let report = load_and_report(&path).unwrap();
    assert_eq!(report.binding_count, 1);
    assert!(report.warnings.is_empty(), "clean file warnings: {:?}", report.warnings);
    let _ = fs::remove_file(&path);
}

#[test]
fn chord_and_key_seq_to_string() {
    let chord = parse_key_sequence("ctrl+k ctrl+x").expect("parse chord");
    assert_eq!(chord_to_string(&chord), "ctrl+k ctrl+x");
    let seq = parse_key_sequence("shift+enter").expect("parse seq");
    assert_eq!(key_seq_to_string(&seq.0[0]), "shift+enter");
}
