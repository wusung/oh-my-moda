use super::*;
use serde_json::json;

fn events(event: &str, n: usize) -> Value {
    json!({event: [{"hooks": vec![json!({"type": "command", "command": "SECRET"}); n]}]})
}

/// 建立外掛目錄並回傳計數。
fn count_with(manifest: Value, files: &[(&str, String)]) -> usize {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().join("plugin");
    std::fs::create_dir_all(root.join("hooks")).unwrap();
    std::fs::write(root.join("plugin.json"), manifest.to_string()).unwrap();
    for (name, content) in files {
        std::fs::write(root.join(name), content).unwrap();
    }
    count(&root)
}

#[test]
fn counts_default_file_and_every_manifest_form() {
    let wrapped = |n| json!({"hooks": events("Stop", n)}).to_string();
    let default = ("hooks/hooks.json", wrapped(1));
    assert_eq!(count_with(json!({}), &[]), 0);
    assert_eq!(count_with(json!({}), &[default.clone()]), 1);
    assert_eq!(count_with(json!({"hooks": events("PreToolUse", 2)}), &[default.clone()]), 3);
    assert_eq!(count_with(json!({"hooks": "./hooks/hooks.json"}), &[default.clone()]), 1, "同一個檔只算一次");
    let mixed = json!({"hooks": ["./extra.json", events("Stop", 4)]});
    assert_eq!(count_with(mixed, &[default, ("extra.json", wrapped(2))]), 7);
}

#[test]
fn ignores_broken_files_and_paths_outside_the_plugin() {
    assert_eq!(count_with(json!({"hooks": 1}), &[("hooks/hooks.json", "{".into())]), 0);
    let outside = json!({"hooks": events("Stop", 1)}).to_string();
    assert_eq!(count_with(json!({"hooks": "../outside.json"}), &[("../outside.json", outside)]), 0);
}

#[test]
fn warning_names_the_plugin_without_controls_or_content() {
    let tmp = tempfile::tempdir().unwrap();
    assert_eq!(warning(tmp.path(), "p"), None);
    std::fs::write(tmp.path().join("plugin.json"), json!({"hooks": events("Stop", 1)}).to_string()).unwrap();
    assert_eq!(
        warning(tmp.path(), "p\u{1b}[2J\n").unwrap(),
        "plugin \"p[2J\": ommd does not run plugin hooks; its hooks will not run (1 hook(s))."
    );
}
