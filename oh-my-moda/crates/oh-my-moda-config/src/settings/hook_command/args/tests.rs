use super::*;
use crate::settings::{HookCommand, Settings};
use serde_json::json;

fn args_of(value: Value) -> HookArgs {
    serde_json::from_value::<HookCommand>(json!({"command": "x", "args": value})).unwrap().args
}

#[test]
fn unset_list_and_invalid_are_distinct() {
    let hook: HookCommand = serde_json::from_value(json!({"command": "x"})).unwrap();
    assert_eq!(hook.args, HookArgs::Unset);
    assert_eq!(args_of(json!([])), HookArgs::List(vec![]));
    assert_eq!(args_of(json!(["x y", "", "$HOME"])), HookArgs::List(vec!["x y".into(), "".into(), "$HOME".into()]));
    for (value, got) in [
        (json!("a"), "string"),
        (json!({}), "object"),
        (Value::Null, "null"),
        (json!(true), "boolean"),
        (json!(["a", 1]), "number at index 1"),
        (json!([["a"]]), "array at index 0"),
    ] {
        assert_eq!(args_of(value.clone()), HookArgs::Invalid(got.to_string()), "{value}");
    }
}

/// 不合法的 `args` 只影響該 hook：整份設定照常載入，警告不含內容；其他類型的同名欄位不警告。
#[test]
fn invalid_args_warn_without_dropping_settings() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("settings.json");
    let body = json!({
        "permissions": {"deny": ["Read"]},
        "hooks": {
            "Notification": [{"hooks": [{"command": "x", "args": "secret"}]}], // 不支援的事件：args 不驗證，由 hook_events 警告
            "Stop": [{"hooks": [{"command": "a", "args": ["ok"]}, {"command": "b", "args": ["secret", 1]}]}],
            "PreToolUse": [{"hooks": [
                {"command": "c", "args": "secret"},
                {"type": "http", "url": "https://example.com/", "args": 1}
            ]}]
        }
    });
    std::fs::write(&path, body.to_string()).unwrap();
    let parsed = Settings::from_file(&path).unwrap();
    assert!(parsed.failures.is_empty() && !parsed.fail_closed, "{:?}", parsed.failures);
    assert_eq!(parsed.settings.permissions.deny, ["Read"]);
    assert_eq!(parsed.settings.hooks.hooks["Stop"][0].hooks.len(), 2);
    let warnings = warnings(&parsed.settings.hooks);
    assert_eq!(warnings.len(), 2, "{warnings:?}");
    assert!(warnings[0].starts_with("hooks.PreToolUse：args") && warnings[0].contains("得到 string"), "{warnings:?}");
    assert!(warnings[1].starts_with("hooks.Stop：args") && warnings[1].contains("number at index 1"), "{warnings:?}");
    assert!(!warnings.concat().contains("secret"));
}
