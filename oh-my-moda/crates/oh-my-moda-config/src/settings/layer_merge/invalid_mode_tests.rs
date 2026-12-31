//! SA-307（REQ-289 FR-289-02）：無效的 `permissions.defaultMode` 經過載入與合併之後的結果。
use super::*;
use crate::permission_mode::PermissionMode;
use serde_json::json;

const INVALID: &str = "permissions.defaultMode：Invalid value";

fn load(files: &[(&str, serde_json::Value)]) -> (Settings, Option<String>, Vec<String>) {
    let dir = tempfile::tempdir().unwrap();
    let mut candidates = Vec::new();
    for (layer, value) in files {
        let path = dir.path().join(format!("{layer}.json"));
        std::fs::write(&path, value.to_string()).unwrap();
        candidates.push((layer.to_string(), path));
    }
    let mut warnings = Vec::new();
    let (layer, fail, _) = merge_paths(candidates, &mut warnings, &mut Vec::new());
    (layer.unwrap().2, fail, warnings)
}

/// 同檔的規則照常採用，不拒絕所有呼叫；只有一行警告，指出檔案。
#[test]
fn rules_in_the_same_file_still_apply() {
    let (s, fail, warnings) =
        load(&[("project", json!({"permissions": {"defaultMode": "bogus", "deny": ["Bash(rm *)"], "ask": ["Read"]}}))]);
    assert_eq!((s.permissions.mode, s.permissions_fail_closed, fail), (PermissionMode::Manual, false, None));
    assert_eq!((s.permissions.deny, s.permissions.ask), (vec!["Bash(rm *)".to_string()], vec!["Read".to_string()]));
    let found: Vec<&String> = warnings.iter().filter(|w| w.contains(INVALID)).collect();
    assert_eq!(found.len(), 1, "{warnings:?}");
    assert!(found[0].contains("project.json") && found[0].contains("fail-closed: 否"), "{}", found[0]);
}

/// 無效值不會改用較低層更寬鬆的模式；較高層的有效值照常優先。
#[test]
fn an_invalid_value_does_not_fall_through_to_a_lower_layer() {
    let user = ("user", json!({"permissions": {"defaultMode": "bypassPermissions"}}));
    let bad = json!({"permissions": {"defaultMode": "plann"}});
    let (s, ..) = load(&[("project", bad.clone()), user.clone()]);
    assert_eq!(s.permissions.mode, PermissionMode::Manual);
    let (s, ..) = load(&[("project", json!({})), user]);
    assert_eq!(s.permissions.mode, PermissionMode::BypassPermissions, "對照：沒有寫這個鍵時用使用者層的值");
    let (s, ..) = load(&[("local", json!({"permissions": {"defaultMode": "plan"}})), ("project", bad)]);
    assert_eq!(s.permissions.mode, PermissionMode::Plan);
}

/// managed 檔的無效值同樣是 `default`，不採用使用者層的模式。
#[test]
fn an_invalid_managed_value_is_default() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("managed.json");
    std::fs::write(&path, r#"{"permissions":{"defaultMode":"plann","deny":["Read"]}}"#).unwrap();
    let managed = read_managed(&path, false, &mut Vec::new()).unwrap();
    assert!(!managed.fail_closed && managed.failures.iter().any(|f| f.starts_with(INVALID)), "{:?}", managed.failures);
    let (user, ..) = load(&[("user", json!({"permissions": {"defaultMode": "bypassPermissions"}}))]);
    let merged = overlay_managed(&user, &managed.settings);
    assert_eq!((merged.permissions.mode, merged.permissions.deny), (PermissionMode::Manual, vec!["Read".to_string()]));
}

/// 其他鍵解析失敗時仍然拒絕（FR-153-13 不變）。
#[test]
fn other_invalid_permission_keys_still_fail_closed() {
    let (s, fail, _) = load(&[("project", json!({"permissions": {"defaultMode": "bogus", "deny": "not-a-list"}}))]);
    assert!(s.permissions.deny.is_empty() && fail.is_some());
}
