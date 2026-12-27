use super::*;
use crate::settings::layer_merge::{merge_paths, read_managed};
use crate::settings::{HookCommand, Settings};
use serde_json::json;
use std::path::PathBuf;

fn hook(on_failure: Value) -> Value {
    json!({"command": "x", "onFailure": on_failure})
}

fn drop_from(mut v: Value) -> (Value, Vec<String>) {
    let failures = drop_invalid(v.as_object_mut().unwrap());
    (v, failures)
}

/// 依高→低順序寫入各層並合併，回傳 (settings, 警告, fail-closed 來源)。
fn merge(files: &[(&str, Value)]) -> (Settings, Vec<String>, Option<String>) {
    let dir = tempfile::tempdir().unwrap();
    let paths: Vec<(String, PathBuf)> = files
        .iter()
        .map(|(name, v)| {
            let path = dir.path().join(format!("{name}.json"));
            std::fs::write(&path, v.to_string()).unwrap();
            (name.to_string(), path)
        })
        .collect();
    let mut warnings = Vec::new();
    let (layer, fail_closed, _) = merge_paths(paths, &mut warnings, &mut Vec::new());
    (layer.unwrap().2, warnings, fail_closed)
}

#[test]
fn valid_values_parse_and_default_is_continue() {
    let parse = |v: Value| serde_json::from_value::<HookCommand>(v).unwrap().on_failure;
    assert_eq!(parse(hook(json!("block"))), HookOnFailure::Block);
    assert_eq!(parse(hook(json!("continue"))), HookOnFailure::Continue);
    assert_eq!(parse(json!({"command": "x"})), HookOnFailure::Continue);
}

#[test]
fn every_invalid_value_removes_only_that_hook() {
    for bad in [json!("fail"), json!("Block"), json!(""), json!(null), json!(true), json!(1), json!([]), json!({})] {
        let input = json!({"hooks": {"PreToolUse": [
            {"hooks": [hook(json!("block"))]},
            {"hooks": [hook(json!("continue")), hook(bad.clone()), {"command": "y"}]}
        ]}});
        let (v, failures) = drop_from(input);
        assert_eq!(failures.len(), 1, "{bad}: {failures:?}");
        assert!(failures[0].starts_with("hooks.PreToolUse.1.hooks.1.onFailure："), "{failures:?}");
        assert!(failures[0].contains(r#""continue"|"block""#), "{failures:?}");
        assert_eq!(v["hooks"]["PreToolUse"][0]["hooks"].as_array().unwrap().len(), 1);
        assert_eq!(v["hooks"]["PreToolUse"][1]["hooks"], json!([hook(json!("continue")), {"command": "y"}]));
        assert!(drop_from(v).1.is_empty(), "重複呼叫不得再有失敗");
    }
}

#[test]
fn matcher_level_field_is_not_validated() {
    let input = json!({"hooks": {"PreToolUse": [{"onFailure": "fail", "hooks": [{"command": "x"}]}]}});
    assert_eq!(drop_from(input.clone()), (input, Vec::new()));
}

#[test]
fn malformed_hooks_section_is_left_to_the_parser() {
    for hooks in [json!("x"), json!({"PreToolUse": 1}), json!({"PreToolUse": [1, {"hooks": 2}, {"hooks": [3]}]})] {
        let input = json!({"hooks": hooks});
        assert_eq!(drop_from(input.clone()), (input, Vec::new()));
    }
}

#[test]
fn permissions_dropped_only_for_pre_tool_use() {
    let with = |event: &str| json!({"permissions": {"deny": ["Read"]}, "hooks": {event: [{"hooks": [hook(json!(1))]}]}});
    let (v, failures) = drop_from(with("PreToolUse"));
    assert!(v.get("permissions").is_none());
    assert!(failures[1].starts_with("permissions："), "{failures:?}");
    let (v, failures) = drop_from(with("Stop"));
    assert_eq!(v["permissions"], json!({"deny": ["Read"]}));
    assert_eq!(failures.len(), 1, "{failures:?}");
}

/// 非法值：同檔 `permissions` 不套用且 fail-closed；其他檔的規則與 hook 保留。
#[test]
fn bad_file_fails_closed_and_other_layers_survive() {
    let (settings, warnings, fail_closed) = merge(&[
        ("project", json!({
            "permissions": {"allow": ["Bash"], "deny": ["Write"]},
            "hooks": {"PreToolUse": [{"hooks": [hook(json!("SECRET")), {"command": "kept"}]}]}
        })),
        ("user", json!({
            "permissions": {"deny": ["Read"]},
            "hooks": {"PreToolUse": [{"hooks": [hook(json!("block"))]}]}
        })),
    ]);
    assert!(fail_closed.unwrap().ends_with("project.json"));
    assert!(settings.permissions.allow.is_empty());
    assert_eq!(settings.permissions.deny, ["Read"]);
    let groups = &settings.hooks.hooks["PreToolUse"];
    assert_eq!(groups[0].hooks[0].on_failure, HookOnFailure::Block);
    assert_eq!(groups[1].hooks.len(), 1);
    assert_eq!(groups[1].hooks[0].command, "kept");
    assert_eq!(warnings.len(), 2, "{warnings:?}");
    assert!(warnings.iter().all(|w| w.contains("project.json") && !w.contains("SECRET")), "{warnings:?}");
}

/// 該檔沒有 `permissions` 就沒有遺失的規則，不影響其他檔的 `permissions`。
#[test]
fn file_without_permissions_does_not_fail_closed() {
    let (settings, warnings, fail_closed) = merge(&[
        ("project", json!({"hooks": {"PreToolUse": [{"hooks": [hook(json!("fail"))]}]}})),
        ("user", json!({"permissions": {"allow": ["Bash"]}})),
    ]);
    assert_eq!(fail_closed, None);
    assert_eq!(settings.permissions.allow, ["Bash"]);
    assert_eq!(warnings.len(), 1, "{warnings:?}");
}

#[test]
fn managed_file_is_validated_too() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("managed.json");
    let body = json!({"permissions": {"deny": ["Read"]}, "hooks": {"PreToolUse": [{"hooks": [hook(json!("fail"))]}]}});
    std::fs::write(&path, body.to_string()).unwrap();
    let parsed = read_managed(&path, false, &mut Vec::new()).unwrap();
    assert!(parsed.fail_closed);
    assert_eq!(parsed.failures.len(), 2, "{:?}", parsed.failures);
    assert!(parsed.settings.hooks.hooks["PreToolUse"][0].hooks.is_empty());
}
