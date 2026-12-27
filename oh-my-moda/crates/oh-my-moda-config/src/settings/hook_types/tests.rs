use super::*;
use crate::settings::hook_on_failure::drop_invalid;
use crate::settings::hook_policy::HookLayers;
use crate::settings::layer_merge::{merge_paths, read_managed};
use serde_json::json;

fn warn(hooks: Value) -> Vec<String> {
    unsupported_warnings(Path::new("/x/settings.json"), &serde_json::from_value(hooks).unwrap())
}

#[test]
fn only_values_outside_the_claude_code_types_are_unknown() {
    for known in KNOWN {
        assert_eq!(unknown_type(&json!({"type": known})), None, "{known}");
    }
    assert_eq!(unknown_type(&json!({"command": "x"})), None);
    for bad in [json!("foo"), json!("Command"), json!(""), json!(null), json!(true), json!(1), json!([]), json!({})] {
        assert!(unknown_type(&json!({"type": bad.clone()})).is_some(), "{bad}");
    }
}

#[test]
fn one_line_per_event_and_type_with_count() {
    let got = warn(json!({
        "Stop": [{"hooks": [{"type": "mcp_tool"}]}],
        "PreToolUse": [
            {"hooks": [{"type": "prompt"}, {"type": "command", "command": "x"}, {"type": "agent"}]},
            {"hooks": [{"type": "prompt"}, {"command": "y"}]}
        ]
    }));
    let line = |event: &str, kind: &str, n: usize| {
        format!("/x/settings.json: hooks.{event}: \"{kind}\" hooks are not supported by ommd and will not run ({n} hook(s)).")
    };
    assert_eq!(got, [line("PreToolUse", "agent", 1), line("PreToolUse", "prompt", 2), line("Stop", "mcp_tool", 1)]);
}

/// `onFailure` 只對 PreToolUse 有作用，其他事件不得宣稱會擋下。
#[test]
fn block_note_only_where_block_takes_effect() {
    let with = |event: &str| warn(json!({event: [{"hooks": [{"type": "agent"}, {"type": "agent", "onFailure": "block"}]}]}));
    assert!(with("PreToolUse")[0].ends_with("(2 hook(s)). Matching actions are blocked because onFailure is \"block\"."));
    assert!(with("Stop")[0].ends_with("(2 hook(s))."));
}

/// 同一群組同時有 `onFailure` 與 `type` 錯誤時，序號以原始檔為準。
#[test]
fn field_paths_use_original_indexes() {
    let mut v = json!({"hooks": {"PreToolUse": [{"hooks": [
        {"command": "a", "onFailure": "bad"},
        {"type": "foo"},
        {"command": "kept"},
        {"type": 1, "onFailure": 1},
        {"type": "agent"}
    ]}]}});
    let failures = drop_invalid(v.as_object_mut().unwrap());
    let paths: Vec<&str> = failures.iter().map(|f| f.split('：').next().unwrap()).collect();
    assert_eq!(paths, [
        "hooks.PreToolUse.0.hooks.0.onFailure",
        "hooks.PreToolUse.0.hooks.1.type",
        "hooks.PreToolUse.0.hooks.3.type",
        "hooks.PreToolUse.0.hooks.3.onFailure",
    ]);
    assert!(failures[1].contains("Unknown hook type") && !failures[1].contains("foo"), "{failures:?}");
    assert_eq!(v["hooks"]["PreToolUse"][0]["hooks"], json!([{"command": "kept"}, {"type": "agent"}]));
    assert!(drop_invalid(v.as_object_mut().unwrap()).is_empty(), "重複呼叫不得再有失敗");
}

/// 不明類型只影響所在檔案；警告指出來源檔，合併後的 hook 保留不支援的類型。
#[test]
fn unknown_type_fails_closed_for_its_file_only() {
    let dir = tempfile::tempdir().unwrap();
    let write = |name: &str, v: Value| {
        let path = dir.path().join(name);
        std::fs::write(&path, v.to_string()).unwrap();
        (name.to_string(), path)
    };
    let project = write("project.json", json!({
        "permissions": {"allow": ["Bash"]},
        "hooks": {"PreToolUse": [{"hooks": [{"type": "SECRET"}, {"command": "kept"}]}]}
    }));
    let user = write("user.json", json!({
        "permissions": {"deny": ["Read"]},
        "hooks": {"PreToolUse": [{"hooks": [{"type": "agent"}]}]}
    }));
    let mut warnings = Vec::new();
    let (layer, fail_closed, _) = merge_paths(vec![project, user], &mut warnings, &mut Vec::new());
    let settings = layer.unwrap().2;
    assert!(fail_closed.unwrap().ends_with("project.json"));
    assert!(settings.permissions.allow.is_empty());
    assert_eq!(settings.permissions.deny, ["Read"]);
    let kinds: Vec<&str> =
        settings.hooks.hooks["PreToolUse"].iter().flat_map(|g| &g.hooks).map(|h| h.kind.as_str()).collect();
    assert_eq!(kinds, ["agent", "command"]);
    assert_eq!(warnings.iter().filter(|w| w.contains("user.json: hooks.PreToolUse: \"agent\"")).count(), 1, "{warnings:?}");
    assert!(warnings.iter().any(|w| w.contains("project.json") && w.contains("Unknown hook type")), "{warnings:?}");
    assert!(warnings.iter().all(|w| !w.contains("SECRET")), "{warnings:?}");
}

/// managed 檔同樣檢查；因 `onFailure` 不合法而未載入的 hook 不計入數量。
#[test]
fn managed_file_counts_only_loaded_hooks() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("managed.json");
    let hooks = json!([{"type": "agent"}, {"type": "agent", "onFailure": "bad"}]);
    std::fs::write(&path, json!({"hooks": {"Stop": [{"hooks": hooks}]}}).to_string()).unwrap();
    let mut warnings = Vec::new();
    let parsed = read_managed(&path, false, &mut warnings).unwrap();
    assert_eq!(parsed.failures.len(), 1, "{:?}", parsed.failures);
    let mut layers = HookLayers::default();
    layers.add("managed", &path, &parsed.settings);
    layers.apply(&mut None, &mut None, &mut warnings, false);
    assert_eq!(warnings.len(), 1, "{warnings:?}");
    assert!(warnings[0].contains("managed.json: hooks.Stop: \"agent\"") && warnings[0].contains("(1 hook(s))"), "{warnings:?}");
}
