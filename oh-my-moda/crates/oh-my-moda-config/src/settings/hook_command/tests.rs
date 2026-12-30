use super::*;
use crate::settings::Settings;
use serde_json::json;

fn timeout_of(value: Value) -> HookTimeout {
    let hook: HookCommand = serde_json::from_value(json!({"command": "x", "timeout": value})).unwrap();
    hook.timeout
}

/// AC-004-05 (d)：沒有 `timeout` 的既有設定照常載入。
#[test]
fn existing_hook_without_timeout_still_loads() {
    let hook: HookCommand = serde_json::from_value(json!({"type": "command", "command": "echo hi"})).unwrap();
    assert_eq!(hook, HookCommand { command: "echo hi".to_string(), ..Default::default() });
    assert_eq!(hook.timeout, HookTimeout::Unset);
}

#[test]
fn positive_numbers_are_accepted() {
    assert_eq!(timeout_of(json!(30)), HookTimeout::After(Duration::from_secs(30)));
    assert_eq!(timeout_of(json!(0.5)), HookTimeout::After(Duration::from_millis(500)));
    assert_eq!(timeout_of(Value::Null), HookTimeout::Unset);
}

#[test]
fn invalid_values_are_kept_as_invalid() {
    for v in [json!(0), json!(-1), json!(-0.5), json!(1e300), json!(1e-12), json!("30"), json!(true), json!([1]), json!({})] {
        assert!(matches!(timeout_of(v.clone()), HookTimeout::Invalid(_)), "{v}");
    }
}

/// 不合法的 `timeout` 只影響該欄位：整份設定與 hook 照常載入，每個一行警告且不印字串內容。
#[test]
fn invalid_timeout_warns_without_dropping_settings() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("settings.json");
    let body = json!({
        "permissions": {"deny": ["Read"]},
        "hooks": {
            "Stop": [{"hooks": [{"command": "a", "timeout": 0}, {"command": "b", "timeout": 5}]}],
            "PreToolUse": [{"hooks": [{"command": "c", "timeout": "secret"}]}]
        }
    });
    std::fs::write(&path, body.to_string()).unwrap();
    let parsed = Settings::from_file(&path, "user").unwrap();
    assert!(parsed.failures.is_empty(), "{:?}", parsed.failures);
    assert!(!parsed.fail_closed);
    assert_eq!(parsed.settings.permissions.deny, vec!["Read".to_string()]);
    assert_eq!(parsed.settings.hooks.hooks["Stop"][0].hooks.len(), 2);
    let warnings = timeout_warnings(&parsed.settings.hooks);
    assert_eq!(warnings.len(), 2, "{warnings:?}");
    assert!(warnings[0].starts_with("hooks.PreToolUse：") && warnings[0].contains("string"), "{warnings:?}");
    assert!(warnings[1].starts_with("hooks.Stop：") && warnings[1].contains("得到 0"), "{warnings:?}");
    assert!(!warnings[0].contains("secret"));
}
