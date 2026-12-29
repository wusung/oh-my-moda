use super::*;
use serde_json::json;

/// 在暫存目錄寫入各層檔案，回傳 (暫存目錄, 高→低候選清單)。不碰 HOME／cwd。
fn layers(files: &[(&str, &str, serde_json::Value)]) -> (tempfile::TempDir, Vec<(String, PathBuf)>) {
    let dir = tempfile::tempdir().unwrap();
    let mut out = Vec::new();
    for (layer, name, v) in files {
        let p = dir.path().join(name);
        std::fs::write(&p, v.to_string()).unwrap();
        out.push((layer.to_string(), p));
    }
    (dir, out)
}

fn merge(files: &[(&str, &str, serde_json::Value)]) -> (FileLayer, Vec<String>, Vec<SettingsSource>) {
    let (_dir, cands) = layers(files);
    let (mut w, mut s) = (Vec::new(), Vec::new());
    let (layer, _, _) = merge_paths(cands, &mut w, &mut s);
    (layer.expect("至少一層"), w, s)
}

#[test]
fn deep_merge_objects_scalars_arrays() {
    let mut base = json!({"a": {"x": 1, "y": [1, 2]}, "s": "low"});
    deep_merge(&mut base, json!({"a": {"y": [2, 3], "z": true}, "s": "high"}));
    assert_eq!(base, json!({"a": {"x": 1, "y": [1, 2, 3], "z": true}, "s": "high"}));
}

#[test]
fn fallback_model_replaced_not_concatenated() {
    let mut base = json!({"fallbackModel": ["a"]}).as_object().unwrap().clone();
    merge_layer(&mut base, json!({"fallbackModel": ["b"]}).as_object().unwrap().clone());
    assert_eq!(base["fallbackModel"], json!(["b"]));
}

#[test]
fn user_model_kept_when_project_only_has_mcp_event_subscriptions() {
    let (l, _, src) = merge(&[
        ("project", "project.json", json!({"mcpEventSubscriptions": true})),
        ("user", "user.json", json!({"model": "user-model"})),
    ]);
    assert_eq!(l.2.model.name, "user-model");
    assert_eq!(src.len(), 2, "兩層都應列入 sources");
}

#[test]
fn permissions_allow_union_across_layers() {
    let (l, _, _) = merge(&[
        ("project", "p.json", json!({"permissions": {"allow": ["Bash(ls)", "Read"]}})),
        ("user", "u.json", json!({"permissions": {"allow": ["Read", "Bash(cargo *)"], "deny": ["WebFetch"]}})),
    ]);
    assert_eq!(l.2.permissions.allow, vec!["Read", "Bash(cargo *)", "Bash(ls)"]);
    assert_eq!(l.2.permissions.deny, vec!["WebFetch"]);
}

#[test]
fn precedence_user_project_local_cli() {
    let m = |n: &str| json!({"model": n});
    let (l, _, _) = merge(&[
        ("custom", "cli.json", m("cli")),
        ("local", "local.json", m("local")),
        ("project", "project.json", m("project")),
        ("user", "user.json", m("user")),
    ]);
    assert_eq!((l.0.as_str(), l.2.model.name.as_str()), ("custom", "cli"));
    let (l, _, _) = merge(&[("local", "l.json", m("local")), ("project", "p.json", m("project"))]);
    assert_eq!(l.2.model.name, "local");
    let (l, _, _) = merge(&[("project", "p.json", m("project")), ("user", "u.json", m("user"))]);
    assert_eq!(l.2.model.name, "project");
}

#[test]
fn managed_wins_over_merged_file_layers() {
    let (l, _, _) = merge(&[
        ("project", "p.json", json!({"tools": ["Read"], "permissions": {"allow": ["Bash(ls)"]}})),
        ("user", "u.json", json!({"permissions": {"deny": ["Bash(rm *)"]}})),
    ]);
    let managed_obj = json!({"tools": ["Grep"], "permissions": {"deny": ["WebFetch"]}});
    let managed = Settings::from_obj(managed_obj.as_object().unwrap().clone(), Path::new("m.json"));
    let m = ("managed".to_string(), PathBuf::from("m.json"), managed.settings, managed.fallback);
    let (s, _, _) = super::super::merge_and_validate(Some(m), Some(l));
    assert_eq!(s.tools, Some(vec!["Grep".to_string()]));
    assert_eq!(s.permissions.deny, vec!["WebFetch", "Bash(rm *)"], "managed 規則在前");
    assert_eq!(s.permissions.allow, vec!["Bash(ls)"]);
}

#[test]
fn bad_field_in_one_layer_does_not_affect_others() {
    let (l, w, _) = merge(&[
        ("project", "p.json", json!({"model": 42, "permissions": {"allow": ["Read"]}})),
        ("user", "u.json", json!({"model": "user-model"})),
    ]);
    assert_eq!(l.2.model.name, "user-model", "壞的 project model 不得蓋掉 user model");
    assert_eq!(l.2.permissions.allow, vec!["Read"]);
    assert!(w.iter().any(|x| x.contains("model")), "應警告壞欄位：{w:?}");
}

#[test]
fn unreadable_layer_fail_closed_others_still_merged() {
    let dir = tempfile::tempdir().unwrap();
    let bad = dir.path().join("bad.json");
    std::fs::write(&bad, "{ not json").unwrap();
    let good = dir.path().join("good.json");
    std::fs::write(&good, json!({"model": "u"}).to_string()).unwrap();
    let (mut w, mut s) = (Vec::new(), Vec::new());
    let cands = vec![("project".to_string(), bad.clone()), ("user".to_string(), good)];
    let (l, fail, _) = merge_paths(cands, &mut w, &mut s);
    assert_eq!(l.unwrap().2.model.name, "u");
    assert_eq!(fail, Some(bad.display().to_string()));
}

#[test]
fn safe_mode_merges_every_layer_without_customizations() {
    let (_dir, cands) = layers(&[
        ("project", "p.json", json!({"permissions": {"allow": ["Read"], "deny": ["WebFetch"]}, "hooks": {"Stop": []}})),
        ("user", "u.json", json!({"model": "u", "permissions": {"allow": ["Edit"], "deny": ["Bash"]}, "skills": {"paths": ["/s"]}})),
    ]);
    let (mut w, mut sources) = (Vec::new(), Vec::new());
    let (layer, fail, _) = merge_candidates(cands, None, true, true, &mut w, &mut sources, &mut HookLayers::default());
    let s = layer.unwrap().2;
    assert_eq!((sources.len(), fail), (2, None));
    assert_eq!(s.model.name, "u");
    assert_eq!(s.permissions.deny, ["Bash", "WebFetch"]);
    assert!(s.hooks.hooks.is_empty() && s.skills.paths.is_empty());
}

/// D-114：專案層的 allow 只在確切受信任時採用，與 safe mode 無關；deny 一律保留。
#[test]
fn project_allow_requires_trust() {
    let (_dir, cands) = layers(&[
        ("project", "p.json", json!({"permissions": {"allow": ["Read"], "deny": ["WebFetch"]}, "allowedTools": ["Grep"]})),
        ("user", "u.json", json!({"permissions": {"allow": ["Edit"]}})),
    ]);
    for safe_mode in [false, true] {
        for (trusted, allow) in [(false, vec!["Edit"]), (true, vec!["Edit", "Read"])] {
            let (layer, _, _) = merge_candidates(cands.clone(), None, safe_mode, trusted, &mut Vec::new(), &mut Vec::new(), &mut HookLayers::default());
            let s = layer.unwrap().2;
            assert_eq!(s.permissions.allow, allow, "safe={safe_mode} trusted={trusted}");
            assert_eq!(s.permissions.deny, ["WebFetch"]);
            assert_eq!(s.allowed_tools.is_some(), trusted);
        }
    }
}

/// 合併使用者層 `low`（低）與專案層（高），斷言專案層觸發 fail-closed 並有對應區段的警告。
fn merge_bad_project(section: &str, bad: &serde_json::Value, low: serde_json::Value) -> Settings {
    let (_dir, cands) = layers(&[("project", "p.json", json!({ section: bad })), ("user", "u.json", low)]);
    let project = cands[0].1.display().to_string();
    let (mut w, mut s) = (Vec::new(), Vec::new());
    let (layer, fail, _) = merge_paths(cands, &mut w, &mut s);
    assert_eq!(fail, Some(project), "{section}={bad} 應 fail-closed");
    assert!(w.iter().any(|x| x.contains(&format!("{section}："))), "{section}={bad} 應有警告：{w:?}");
    layer.expect("至少一層").2
}

/// D-117：serde derive 接受陣列並依欄位順序填值，不得藉此繞過專案層守衛或蓋掉使用者的規則。
#[test]
fn non_object_permissions_fail_closed_and_keep_user_rules() {
    for bad in [
        json!(["bypassPermissions"]),
        json!(["default", "auto"]),
        json!([]),
        json!("bypassPermissions"),
        json!(1),
        json!(null),
    ] {
        let p = merge_bad_project("permissions", &bad, json!({})).permissions;
        assert_eq!(p, PermissionsSettings::default(), "{bad}");

        let user = json!({"permissions": {"mode": "plan", "prompts": "none", "deny": ["WebFetch"]}});
        let p = merge_bad_project("permissions", &bad, user).permissions;
        assert_eq!(p.mode, crate::permission_mode::PermissionMode::Plan, "{bad}");
        assert_eq!(p.prompts, crate::permission_prompts::PermissionPrompts::Deny, "{bad}");
        assert_eq!(p.deny, vec!["WebFetch"], "{bad}");
    }
}

#[test]
fn non_object_sandbox_fail_closed_and_keeps_user_sandbox() {
    for bad in [json!([]), json!([false]), json!("off"), json!(null)] {
        let user = json!({"sandbox": {"enabled": true, "filesystem": {"denyRead": ["/secret"]}}});
        let s = merge_bad_project("sandbox", &bad, user).sandbox;
        assert!(s.enabled, "{bad}");
        assert_eq!(s.filesystem.deny_read, vec!["/secret"], "{bad}");
    }
}

/// 同一規則適用所有層：使用者層與 managed 層寫陣列也算解析失敗。
#[test]
fn non_object_sections_fail_closed_in_every_layer() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("s.json");
    for section in ["permissions", "sandbox"] {
        std::fs::write(&path, json!({ section: [] }).to_string()).unwrap();
        let managed = |safe_mode| read_managed(&path, safe_mode, &mut Vec::new()).unwrap();
        for parsed in [managed(false), managed(true), Settings::from_file(&path).unwrap()] {
            assert!(parsed.fail_closed, "{section}");
            assert!(!parsed.settings.layer_keys.has(section), "{section}");
        }
        for layer in ["user", "local", "custom"] {
            let (mut w, mut s) = (Vec::new(), Vec::new());
            let (_, fail, _) = merge_paths(vec![(layer.to_string(), path.clone())], &mut w, &mut s);
            assert!(fail.is_some(), "{layer} {section}");
        }
    }
}

#[test]
fn file_tools_key_warns_deprecated_per_layer() {
    // REQ-016 OQ-5：設定檔 `tools` 鍵保留一版，每層出現時印一行棄用警告；仍生效。
    let (l, w, _) = merge(&[
        ("project", "p.json", json!({"tools": ["Read"]})),
        ("user", "u.json", json!({"model": "m"})),
    ]);
    assert_eq!(l.2.tools, Some(vec!["Read".to_string()]), "tools 鍵仍需生效");
    let hits: Vec<&String> = w.iter().filter(|x| x.contains("tools 鍵已棄用")).collect();
    assert_eq!(hits.len(), 1, "只有含 tools 的層警告一次：{w:?}");
    assert!(hits[0].contains("project 層"), "警告需指名層：{hits:?}");
}

#[test]
fn file_without_tools_key_has_no_deprecation_warning() {
    let (_, w, _) = merge(&[("user", "u.json", json!({"model": "m"}))]);
    assert!(!w.iter().any(|x| x.contains("tools 鍵已棄用")), "{w:?}");
}

/// D-191：專案層的 `autoMode` 一律不採用，使用者層／managed／`--settings` 照常採用。
#[test]
fn d191_project_auto_mode_ignored_user_value_wins() {
    // 清單順序：高層在前，user 放最後。
    let (l, w, _) = merge(&[
        (
            "project",
            "project.json",
            json!({"autoMode": {"allow": ["P"], "hard_deny": ["P"]}}),
        ),
        (
            "local",
            "local.json",
            json!({"autoMode": {"allow": ["L"], "hard_deny": ["L"]}}),
        ),
        (
            "user",
            "user.json",
            json!({"autoMode": {"allow": ["USER"]}}),
        ),
    ]);
    let value = serde_json::to_value(&l.2.auto_mode).unwrap();
    assert_eq!(
        value.get("allow").and_then(|v| v.as_array()).and_then(|a| a.first()).and_then(|v| v.as_str()),
        Some("USER"),
        "使用者層 autoMode 應勝出：{value}"
    );
    let text = serde_json::to_string(&value).unwrap();
    assert!(!text.contains("\"P\""), "不得含專案層的 P：{text}");
    assert!(!w.iter().any(|x| x.contains("autoMode")), "不得有 autoMode 警告：{w:?}");
}

/// D-191：`custom`（`--settings`）層的 `autoMode` 照常採用（custom 優先於 project）。
#[test]
fn d191_custom_auto_mode_applied() {
    let (l, _, _) = merge(&[
        ("custom", "cli.json", json!({"autoMode": {"allow": ["CUSTOM"]}})),
        ("project", "p.json", json!({"autoMode": {"allow": ["P"]}})),
    ]);
    let value = serde_json::to_value(&l.2.auto_mode).unwrap();
    assert_eq!(
        value.get("allow").and_then(|v| v.as_array()).and_then(|a| a.first()).and_then(|v| v.as_str()),
        Some("CUSTOM"),
        "custom 層 autoMode 應勝出：{value}"
    );
}

/// D-191：project 有 autoMode 時，warnings 不得含 `autoMode：`；permissions.deny 含 WebFetch；
/// disable_auto_mode 是 GateValue::On。
#[test]
fn d191_project_auto_mode_warnings_permissions_disable_auto_mode() {
    let (l, w, _) = merge(&[(
        "project",
        "p.json",
        json!({
            "autoMode": 42,
            "permissions": {"deny": ["WebFetch"]},
            "disableAutoMode": "disable"
        }),
    )]);
    assert!(
        !w.iter().any(|x| x.contains("autoMode：")),
        "不得含 autoMode： 警告：{w:?}"
    );
    assert_eq!(l.2.permissions.deny, vec!["WebFetch"]);
    assert_eq!(l.2.disable_auto_mode, crate::permission_gate::GateValue::On);
}

/// D-146：較高層以字串設定模型名稱時，較低層物件的 endpoint 與 api_key 保留；`from_bare_string` 為 true。
/// 清單順序：高層在前，user 放最後；project／local／custom 三種層各自單獨疊上字串。
#[test]
fn bare_string_model_keeps_lower_endpoint_and_api_key() {
    let user = json!({"name": "user-model", "endpoint": "http://user.test", "api_key": "user-key"});
    for (layer, name, upper) in [
        ("project", "p.json", json!("proj-model")),
        ("local", "l.json", json!("local-model")),
        ("custom", "c.json", json!("custom-model")),
    ] {
        let (l, _, _) = merge(&[(layer, name, upper.clone()), ("user", "u.json", user.clone())]);
        assert_eq!(l.2.model.name, upper.as_str().unwrap(), "{layer}");
        assert_eq!(l.2.model.endpoint, "http://user.test", "{layer}");
        assert_eq!(l.2.model.api_key, "user-key", "{layer}");
        assert!(l.2.model.from_bare_string, "{layer}");
    }
}

/// D-146：user 物件、project 字串 `"opus"`、local 只有 `{"permissions":{}}`：模型名是 `opus`，
/// `from_bare_string` 為 true，沒寫 `model` 的層不影響。
#[test]
fn bare_string_model_alias_with_no_model_layer() {
    let user = json!({"name": "user-model", "endpoint": "http://user.test", "api_key": "user-key"});
    // 清單順序：高層在前，user 放最後。
    let (l, _, _) = merge(&[
        ("local", "l.json", json!({"permissions": {}})),
        ("project", "p.json", json!("opus")),
        ("user", "u.json", user),
    ]);
    assert_eq!(l.2.model.name, "opus");
    assert_eq!(l.2.model.endpoint, "http://user.test");
    assert_eq!(l.2.model.api_key, "user-key");
    assert!(l.2.model.from_bare_string);
}

/// D-146：user 字串、project 物件（三個欄位都寫）：project 物件整體取代，`from_bare_string` 為 false，
/// 三個值都取 project。
#[test]
fn object_over_string_is_not_bare() {
    // 清單順序：高層在前，user 放最後。
    let (l, _, _) = merge(&[
        (
            "project",
            "p.json",
            json!({"name": "proj-model", "endpoint": "http://proj.test", "api_key": "proj-key"}),
        ),
        ("user", "u.json", json!("user-model")),
    ]);
    assert_eq!(l.2.model.name, "proj-model");
    assert_eq!(l.2.model.endpoint, "http://proj.test");
    assert_eq!(l.2.model.api_key, "proj-key");
    assert!(!l.2.model.from_bare_string);
}

