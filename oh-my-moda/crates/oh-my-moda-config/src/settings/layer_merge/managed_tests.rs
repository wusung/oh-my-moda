//! D-100：managed 層與 file 層並存時，managed 有出現的鍵逐鍵優先；沒出現的鍵取 file 層。
use super::*;
use crate::permission_gate::GateValue;
use crate::settings::{merge_and_validate, PermissionMode, PermissionPrompts};
use serde_json::json;

fn layer(name: &str, v: Value) -> FileLayer {
    let path = PathBuf::from(format!("{name}.json"));
    let parsed = Settings::from_obj(v.as_object().unwrap().clone(), &path);
    (name.to_string(), path, parsed.settings, parsed.fallback)
}

fn merged(managed: Value, file: Value) -> Settings {
    merge_and_validate(Some(layer("managed", managed)), Some(layer("project", file))).0
}

fn perms(managed: Value, file: Value) -> crate::settings::PermissionsSettings {
    merged(json!({"permissions": managed}), json!({"permissions": file})).permissions
}

#[test]
fn managed_default_mode_wins() {
    let p = perms(json!({"defaultMode": "plan"}), json!({"defaultMode": "bypassPermissions"}));
    assert_eq!(p.mode, PermissionMode::Plan);
    // 舊鍵名 `mode` 與 `defaultMode` 混用時同樣以 managed 為準。
    let p = perms(json!({"mode": "plan"}), json!({"defaultMode": "bypassPermissions"}));
    assert_eq!(p.mode, PermissionMode::Plan);
}

#[test]
fn managed_prompts_wins() {
    let p = perms(json!({"prompts": "none"}), json!({"prompts": "auto"}));
    assert_eq!(p.prompts, PermissionPrompts::Deny);
}

#[test]
fn managed_deny_instead_of_prompting_wins() {
    let p = perms(json!({"denyInsteadOfPrompting": true}), json!({"denyInsteadOfPrompting": false}));
    assert!(p.deny_instead_of_prompting);
}

#[test]
fn managed_other_permission_scalars_win() {
    let file = json!({"plansDirectory": "/file", "block_writes_outside_working_directories": false});
    for key in ["plansDirectory", "plans_directory"] {
        let p = perms(json!({key: "/managed", "block_writes_outside_working_directories": true}), file.clone());
        assert_eq!(p.plans_directory, "/managed", "{key}");
        assert!(p.block_writes_outside_working_directories);
    }
}

#[test]
fn managed_explicit_default_values_win() {
    let p = perms(
        json!({"defaultMode": "default", "prompts": "host", "denyInsteadOfPrompting": false,
               "block_writes_outside_working_directories": false}),
        json!({"defaultMode": "bypassPermissions", "prompts": "auto", "denyInsteadOfPrompting": true,
               "block_writes_outside_working_directories": true}),
    );
    assert_eq!(p.mode, PermissionMode::Manual);
    assert_eq!(p.prompts, PermissionPrompts::User);
    assert!(!p.deny_instead_of_prompting);
    assert!(!p.block_writes_outside_working_directories);
}

#[test]
fn managed_explicit_default_section_wins() {
    let s = merged(json!({"sandbox": {"enabled": false}}), json!({"sandbox": {"enabled": true}}));
    assert!(!s.sandbox.enabled);
}

#[test]
fn managed_bare_model_keeps_file_endpoint_and_key() {
    let file = json!({"model": {"name": "f", "endpoint": "https://file.example", "api_key": "fake-file"}});
    let m = merged(json!({"model": "x"}), file).model;
    assert_eq!(
        (m.name.as_str(), m.endpoint.as_str(), m.api_key.as_str(), m.from_bare_string),
        ("x", "https://file.example", "fake-file", true)
    );
}

/// managed 物件（name 為 x）與含 endpoint／api_key 的 file 層合併後的 (name, endpoint, api_key)。
fn merged_model_object(endpoint: &str, api_key: &str) -> (String, String, String) {
    let file = json!({"model": {"name": "f", "endpoint": "https://file.example", "api_key": "fake-file"}});
    let managed = json!({"model": {"name": "x", "endpoint": endpoint, "api_key": api_key}});
    let m = merged(managed, file).model;
    assert!(!m.from_bare_string);
    (m.name, m.endpoint, m.api_key)
}

#[test]
fn managed_api_key_never_uses_file_endpoint() {
    let got = merged_model_object("", "fake-managed");
    assert_eq!(got, ("x".into(), "".into(), "fake-managed".into()));
}

#[test]
fn managed_endpoint_and_key_both_win() {
    let got = merged_model_object("https://managed.example", "fake-managed");
    assert_eq!(got, ("x".into(), "https://managed.example".into(), "fake-managed".into()));
}

/// managed 以 `providers.moda.apiKey` 給金鑰（可另加 model），與含 endpoint 的 file 層合併。
fn merged_provider_key(api_key: &str, model: Option<Value>) -> Settings {
    let mut managed = json!({"providers": {DEFAULT_PROVIDER: {"apiKey": api_key}}});
    if let Some(model) = model {
        managed["model"] = model;
    }
    merged(managed, json!({"model": {"name": "f", "endpoint": "https://file.example", "api_key": "fake-file"}}))
}

#[test]
fn managed_provider_key_without_model_never_uses_file_endpoint() {
    let s = merged_provider_key("fake-managed", None);
    assert_eq!((s.model.name.as_str(), s.model.endpoint.as_str()), ("f", ""));
    assert_eq!(config_key(&s, DEFAULT_PROVIDER).as_deref(), Some("fake-managed"));
}

#[test]
fn managed_provider_key_with_bare_model_never_uses_file_endpoint() {
    let s = merged_provider_key("fake-managed", Some(json!("x")));
    assert_eq!((s.model.name.as_str(), s.model.endpoint.as_str()), ("x", ""));
    assert_eq!(config_key(&s, DEFAULT_PROVIDER).as_deref(), Some("fake-managed"));
}

#[test]
fn managed_provider_key_with_model_object_uses_managed_endpoint() {
    for endpoint in ["https://managed.example", ""] {
        let model = json!({"name": "x", "endpoint": endpoint, "api_key": ""});
        let s = merged_provider_key("fake-managed", Some(model));
        assert_eq!((s.model.name.as_str(), s.model.endpoint.as_str()), ("x", endpoint));
        assert_eq!(config_key(&s, DEFAULT_PROVIDER).as_deref(), Some("fake-managed"));
    }
}

#[test]
fn managed_empty_provider_key_keeps_file_endpoint() {
    let s = merged_provider_key("", None);
    assert_eq!(s.model.endpoint, "https://file.example");
}

#[test]
fn managed_model_object_empty_fields_fall_back_to_file() {
    let got = merged_model_object("", "");
    assert_eq!(got, ("x".into(), "https://file.example".into(), "fake-file".into()));
    // managed 未給名稱：file 層的裸字串名稱與別名解析旗標一併保留。
    let managed = json!({"model": {"name": "", "endpoint": "https://managed.example", "api_key": ""}});
    let m = merged(managed, json!({"model": "opus"})).model;
    assert_eq!((m.name.as_str(), m.endpoint.as_str()), ("opus", "https://managed.example"));
    assert!(m.from_bare_string);
}

#[test]
fn keys_absent_from_managed_come_from_file() {
    let s = merged(
        json!({"permissions": {"deny": ["WebFetch"]}, "vim": {}}),
        json!({"model": "f", "outputStyle": "Explanatory", "vim": {"editorMode": "vim"},
               "permissions": {"defaultMode": "acceptEdits", "prompts": "none", "denyInsteadOfPrompting": true,
                               "plansDirectory": "/file", "deny": ["Bash(rm *)"]}}),
    );
    assert_eq!((s.model.name.as_str(), s.output_style.as_deref()), ("f", Some("Explanatory")));
    assert_eq!(s.vim.editor_mode, crate::settings::vim::EditorMode::Vim, "空物件沒有設定任何鍵");
    assert_eq!(s.permissions.mode, PermissionMode::AcceptEdits);
    assert_eq!(s.permissions.prompts, PermissionPrompts::Deny);
    assert!(s.permissions.deny_instead_of_prompting);
    assert_eq!(s.permissions.plans_directory, "/file");
    assert_eq!(s.permissions.deny, vec!["WebFetch", "Bash(rm *)"], "managed 規則在前");
}

#[test]
fn single_layer_is_unchanged() {
    let v = json!({"model": "x", "permissions": {"defaultMode": "plan", "prompts": "none"}});
    let only_managed = merge_and_validate(Some(layer("managed", v.clone())), None).0;
    let only_file = merge_and_validate(None, Some(layer("project", v))).0;
    for s in [only_managed, only_file] {
        assert_eq!(s.model.name, "x");
        assert_eq!(s.permissions.mode, PermissionMode::Plan);
        assert_eq!(s.permissions.prompts, PermissionPrompts::Deny);
    }
}

#[test]
fn unparsable_managed_sections_are_not_treated_as_set() {
    let managed = json!({"model": 42, "permissions": {"defaultMode": "bogus", "prompts": "none"}});
    let parsed = Settings::from_obj(managed.as_object().unwrap().clone(), Path::new("managed.json"));
    assert!(parsed.fail_closed, "managed permissions 解析失敗仍須 fail-closed");
    let s = merged(managed, json!({"model": "f", "permissions": {"defaultMode": "plan"}}));
    assert_eq!(s.model.name, "f");
    assert_eq!(s.permissions.mode, PermissionMode::Plan, "壞區段不得以預設值蓋掉 file 層");
}

#[test]
fn managed_false_does_not_lift_file_gates() {
    let gates = |v: Value| {
        json!({"disableAutoMode": v, "permissions": {"disableBypassPermissionsMode": v, "disableAutoMode": v}})
    };
    for (managed, file) in [(json!(false), json!("disable")), (json!("disable"), json!(false))] {
        let s = merged(gates(managed), gates(file));
        assert_eq!(s.disable_auto_mode, GateValue::On);
        assert_eq!(s.permissions.disable_auto_mode, GateValue::On);
        assert_eq!(s.permissions.disable_bypass_permissions_mode, GateValue::On);
    }
}
