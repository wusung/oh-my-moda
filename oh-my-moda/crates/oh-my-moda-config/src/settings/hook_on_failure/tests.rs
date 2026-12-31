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

/// `hooks` 本身不是物件時由解析器回報；事件之下的結構錯誤逐項回報並移除（SA-127）。
#[test]
fn malformed_hooks_section_is_left_to_the_parser() {
    let input = json!({"hooks": "x"});
    assert_eq!(drop_from(input.clone()), (input, Vec::new()));

    let (v, failures) = drop_from(json!({"hooks": {"PreToolUse": [1, {"hooks": 2}, {"hooks": [3]}]}}));
    assert_eq!(v, json!({"hooks": {"PreToolUse": [{"hooks": []}]}}));
    assert_eq!(failures.len(), 3, "{failures:?}");
    for (failure, place) in failures.iter().zip(["0：", "1：", "2.hooks.0："]) {
        assert!(failure.starts_with(&format!("hooks.PreToolUse.{place}")), "{failures:?}");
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

/// 群組壞掉不影響同事件的其他群組。
#[test]
fn bad_group_does_not_affect_other_groups_in_same_event() {
    let input = json!({"hooks": {"PreToolUse": [
        {"matcher": "Bash", "hooks": [{"command": "keep"}]},
        {"hooks": 5},
        {"matcher": "Write", "hooks": [{"command": "keep2"}]}
    ]}});
    let (v, failures) = drop_from(input);
    assert_eq!(failures.len(), 1, "{failures:?}");
    assert!(failures[0].starts_with("hooks.PreToolUse.1：hooks 必須是陣列"), "{failures:?}");
    let groups = &v["hooks"]["PreToolUse"];
    assert_eq!(groups.as_array().unwrap().len(), 2);
    assert_eq!(groups[0]["hooks"][0]["command"], "keep");
    assert_eq!(groups[1]["hooks"][0]["command"], "keep2");
}

/// 事件的值壞掉不影響其他事件。
#[test]
fn bad_event_value_does_not_affect_other_events() {
    let input = json!({"hooks": {
        "PreToolUse": "x",
        "Stop": [{"hooks": [{"command": "keep"}]}]
    }});
    let (v, failures) = drop_from(input);
    assert_eq!(failures.len(), 1, "{failures:?}");
    assert!(failures[0].starts_with("hooks.PreToolUse：必須是陣列"), "{failures:?}");
    assert_eq!(v["hooks"]["Stop"][0]["hooks"][0]["command"], "keep");
}

/// 索引以原本的位置計算。
#[test]
fn hook_index_uses_original_position() {
    let input = json!({"hooks": {"PreToolUse": [
        {"hooks": [{"command": "a"}, {"command": 5}, {"command": "c"}]}
    ]}});
    let (v, failures) = drop_from(input);
    assert_eq!(failures.len(), 1, "{failures:?}");
    assert!(failures[0].starts_with("hooks.PreToolUse.0.hooks.1.command：必須是字串"), "{failures:?}");
    let hooks = &v["hooks"]["PreToolUse"][0]["hooks"];
    assert_eq!(hooks.as_array().unwrap().len(), 2);
    assert_eq!(hooks[0]["command"], "a");
    assert_eq!(hooks[1]["command"], "c");
}

/// 同一個檔有 permissions 與壞掉的 hook：PreToolUse 移除 permissions；Stop 保留。
#[test]
fn bad_hook_drops_permissions_only_for_pre_tool_use() {
    let pre = json!({"permissions": {"deny": ["Read"]}, "hooks": {"PreToolUse": [{"hooks": [{"command": 5}]}]}});
    let (v, failures) = drop_from(pre);
    assert!(v.get("permissions").is_none());
    assert_eq!(failures.len(), 2, "{failures:?}");
    assert!(failures.iter().any(|f| f.starts_with("permissions：")), "{failures:?}");
    let stop = json!({"permissions": {"deny": ["Read"]}, "hooks": {"Stop": [{"hooks": [{"command": 5}]}]}});
    let (v, failures) = drop_from(stop);
    assert_eq!(v["permissions"], json!({"deny": ["Read"]}));
    assert_eq!(failures.len(), 1, "{failures:?}");
}

/// 對清理過的物件再呼叫一次沒有失敗。
#[test]
fn cleaned_object_has_no_failure_on_second_call() {
    let input = json!({"hooks": {"PreToolUse": [
        {"hooks": [{"command": 5}]}
    ]}});
    let (v, failures) = drop_from(input);
    assert_eq!(failures.len(), 1, "{failures:?}");
    assert!(drop_from(v).1.is_empty());
}
