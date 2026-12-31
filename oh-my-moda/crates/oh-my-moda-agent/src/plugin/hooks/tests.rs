use super::*;
use serde_json::{Map, Value};
use serde_json::json;

/// SA-392：行內事件表（代理定義的 `hooks`）。
#[test]
fn load_table_parses_inline_event_table() {
    let mut table = Map::new();
    table.insert("PreToolUse".to_string(), json!([{"hooks": [{"type": "command", "command": "echo hi"}]}]));
    let loaded = load::load_table("agent.md", &table).unwrap();
    assert_eq!(loaded.hooks.len(), 1);
    assert_eq!(loaded.hooks[0].event, "PreToolUse");
    assert!(loaded.problems.is_empty());
}

#[test]
fn load_table_unknown_event_skipped_but_other_kept() {
    let mut table = Map::new();
    table.insert("NoSuchEvent".to_string(), json!([{"hooks": [{"type": "command", "command": "x"}]}]));
    table.insert("PostToolUse".to_string(), json!([{"hooks": [{"type": "command", "command": "y"}]}]));
    let loaded = load::load_table("agent.md", &table).unwrap();
    assert_eq!(loaded.hooks.len(), 1);
    assert_eq!(loaded.hooks[0].event, "PostToolUse");
    assert_eq!(loaded.problems.len(), 1);
    assert!(loaded.problems[0].skipped);
}

#[test]
fn load_table_guard_event_format_error_is_err() {
    let mut table = Map::new();
    table.insert("PreToolUse".to_string(), json!("not an array"));
    let err = load::load_table("agent.md", &table).unwrap_err();
    assert!(!err.reason.is_empty(), "{:?}", err);
}

/// FR-311-13：不支援的事件與類型略過並警告一次；尚未支援的欄位警告但照常執行；警告不含 hook 內容。
#[test]
fn unsupported_items_are_skipped_or_warned_without_content() {
    let tmp = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(tmp.path().join("hooks")).unwrap();
    std::fs::write(
        tmp.path().join("hooks/hooks.json"),
        r#"{"hooks": {
            "SessionStart": [{"hooks": [{"type": "command", "command": "SECRET-EVENT"}]}],
            "Stop": [{"hooks": [
                {"type": "prompt", "command": "SECRET-TYPE"},
                {"type": "command", "command": "ok", "if": "SECRET-IF", "async": true}
            ]}]
        }}"#,
    )
    .unwrap();
    let loaded = load::load(tmp.path()).unwrap();
    let commands: Vec<&str> = loaded.hooks.iter().flat_map(|h| h.group.hooks.iter().map(|c| c.command.as_str())).collect();
    assert_eq!(commands, ["ok"], "只有支援的類型與事件執行");
    let reasons: Vec<&str> = loaded.problems.iter().map(|p| p.reason.as_str()).collect();
    assert_eq!(reasons.len(), 4, "{reasons:?}");
    assert_eq!(loaded.problems.iter().filter(|p| !p.skipped).count(), 2, "if、async 只警告");
    for secret in ["SECRET-EVENT", "SECRET-TYPE", "SECRET-IF"] {
        assert!(!reasons.iter().any(|r| r.contains(secret)), "警告不含 hook 內容：{reasons:?}");
    }
}

#[test]
fn present_counts_a_broken_hook_file_or_a_declared_hooks_key() {
    let tmp = tempfile::tempdir().unwrap();
    assert!(!present(tmp.path()));
    std::fs::create_dir_all(tmp.path().join("hooks")).unwrap();
    std::fs::write(tmp.path().join("hooks/hooks.json"), "{").unwrap();
    assert!(present(tmp.path()), "損壞的 hooks.json 仍算外掛含有 hook");

    let manifest = tempfile::tempdir().unwrap();
    std::fs::write(manifest.path().join("plugin.json"), r#"{"hooks": "./missing.json"}"#).unwrap();
    assert!(present(manifest.path()));
}

#[test]
fn manifest_file_needs_dot_slash_and_stays_inside_the_plugin() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().join("plugin");
    std::fs::create_dir_all(&root).unwrap();
    let root = root.canonicalize().unwrap();
    std::fs::write(root.join("hooks.json"), "{}").unwrap();
    std::fs::write(tmp.path().join("outside.json"), "{}").unwrap();
    assert_eq!(manifest_file(&root, "hooks.json"), Err("路徑必須以 ./ 開頭"));
    assert_eq!(manifest_file(&root, "./nope.json"), Err("路徑不存在"));
    assert_eq!(manifest_file(&root, "./../outside.json"), Err("路徑解析後在外掛目錄外"));
    assert_eq!(manifest_file(&root, "./hooks.json"), Ok(root.join("hooks.json").canonicalize().unwrap()));
}
