use super::*;
use serde_json::json;

fn strip(layer: &str, v: Value) -> (Value, Option<String>) {
    let Value::Object(mut obj) = v else { panic!("物件") };
    let warning = strip_disabled(layer, Path::new("/x/settings.json"), &mut obj);
    (Value::Object(obj), warning)
}

fn customized() -> Value {
    json!({
        "hooks": {"Stop": []}, "statusLine": {"command": "x"}, "skills": {"paths": ["/s"]},
        "keybindings": {"bindings": {}}, "outputStyle": "Mine",
        "model": "m", "sandbox": {"enabled": true}, "availableModels": ["m"], "disableAutoMode": "disable",
    })
}

#[test]
fn custom_items_removed_general_settings_kept() {
    let kept = json!({"model": "m", "sandbox": {"enabled": true}, "availableModels": ["m"], "disableAutoMode": "disable"});
    for layer in ["user", "project", "local", "custom"] {
        assert_eq!(strip(layer, customized()), (kept.clone(), None), "{layer}");
    }
}

#[test]
fn managed_keeps_hooks_and_status_line() {
    let (v, warning) = strip("managed", customized());
    assert!(v.get("hooks").is_some() && v.get("statusLine").is_some());
    assert!(v.get("skills").is_none() && v.get("keybindings").is_none() && v.get("outputStyle").is_none());
    assert_eq!(warning, None);
}

#[test]
fn builtin_output_style_kept() {
    for name in BUILTIN_STYLES {
        assert_eq!(strip("user", json!({"outputStyle": name})).0, json!({"outputStyle": name}));
    }
}

#[test]
fn allow_rules_removed_from_project_layers_only() {
    let v = json!({"permissions": {"allow": ["Read"], "deny": ["Bash"], "ask": ["Edit"]}, "allowedTools": ["Read"], "disallowedTools": ["Write"]});
    for layer in ["project", "local"] {
        let (got, warning) = strip(layer, v.clone());
        assert_eq!(got, json!({"permissions": {"deny": ["Bash"], "ask": ["Edit"]}, "disallowedTools": ["Write"]}), "{layer}");
        assert!(warning.unwrap().contains("/x/settings.json"));
    }
    for layer in ["user", "custom", "managed"] {
        assert_eq!(strip(layer, v.clone()), (v.clone(), None), "{layer}");
    }
}

/// 形狀錯誤的 permissions 保留給後續解析判 fail-closed。
#[test]
fn malformed_permissions_left_for_fail_closed() {
    assert_eq!(strip("project", json!({"permissions": ["x"]})).0, json!({"permissions": ["x"]}));
}
