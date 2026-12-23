use super::*;
use crate::settings::layer_merge::{merge_paths, read_managed};
use serde_json::json;

fn switches(value: Value) -> HookSwitches {
    HookSwitches::parse(value.as_object().unwrap())
}

/// AC-167-10：`disableAllHooks`（managed／其他層／未設）× `allowManagedHooksOnly`（true／false／未設）。
#[test]
fn nine_combinations() {
    use HookScope::*;
    let only = ManagedOnly(RestrictedBy::AllowManagedHooksOnly);
    let by_disable = ManagedOnly(RestrictedBy::DisableAllHooks);
    for (managed_disable, other, wants) in [
        (json!({"disableAllHooks": true}), None, [Disabled, Disabled, Disabled]),
        (json!({}), Some(true), [only, by_disable, by_disable]),
        (json!({}), None, [only, All, All]),
    ] {
        for (managed_only, want) in [Some(true), Some(false), None].into_iter().zip(wants) {
            let mut managed = managed_disable.clone();
            if let Some(v) = managed_only {
                managed[MANAGED_ONLY] = json!(v);
            }
            assert_eq!(evaluate(&switches(managed.clone()), &[("user", other)]), want, "{managed} {other:?}");
        }
    }
}

/// 不合法的 `allowManagedHooksOnly` 仍從嚴求值，供不會中止的指令（如 `doctor`）使用。
#[test]
fn invalid_managed_only_is_restrictive() {
    for value in [json!("false"), json!(null), json!(0)] {
        let scope = evaluate(&switches(json!({"allowManagedHooksOnly": value})), &[]);
        assert_eq!(scope, HookScope::ManagedOnly(RestrictedBy::AllowManagedHooksOnly));
    }
}

/// 同一層有多個檔時，專案層的 `false` 不擋住另一個專案檔的 `true`。
#[test]
fn project_false_counts_as_unset() {
    let scope = |others: &[(&str, Option<bool>)]| evaluate(&HookSwitches::default(), others);
    let disabled = HookScope::ManagedOnly(RestrictedBy::DisableAllHooks);
    assert_eq!(scope(&[("project", Some(true)), ("project", Some(false))]), disabled);
    assert_eq!(scope(&[("user", Some(true)), ("user", Some(false))]), HookScope::All);
    assert_eq!(scope(&[("user", Some(true)), ("project", None), ("local", None)]), disabled);
}

#[test]
fn merge_keeps_every_event_with_managed_first() {
    let hooks = |v: Value| serde_json::from_value::<HooksSettings>(v).unwrap();
    let file = hooks(json!({"Stop": [{"matcher": "file"}], "PreToolUse": [{"matcher": "file"}]}));
    let merged = merge(&file, &hooks(json!({"Stop": [{"matcher": "managed"}], "Interrupt": []})));
    let matchers: Vec<&str> = merged.hooks["Stop"].iter().map(|g| g.matcher.as_str()).collect();
    assert_eq!(matchers, ["managed", "file"]);
    assert_eq!(merged.hooks["PreToolUse"].len(), 1);
}

/// 不載入的 hooks 含 PreToolUse 時，同檔 `permissions` 比照其他不合法的把關 hook fail-closed。
#[test]
fn invalid_disable_all_drops_the_hooks_of_that_file() {
    let load = |event: &str| {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("user.json");
        let v = json!({
            "disableAllHooks": "MARK",
            "hooks": {event: [{"hooks": [{"command": "x"}]}]},
            "permissions": {"allow": ["Bash"]}
        });
        std::fs::write(&path, v.to_string()).unwrap();
        let mut warnings = Vec::new();
        let (layer, fail) = merge_paths(vec![("user".into(), path)], &mut warnings, &mut Vec::new());
        assert!(warnings.iter().any(|w| w.contains("user.json") && w.contains(DISABLE_ALL)), "{warnings:?}");
        assert!(warnings.iter().all(|w| !w.contains("MARK")), "{warnings:?}");
        let settings = layer.unwrap().2;
        assert!(settings.hooks.hooks.is_empty());
        (settings.permissions.allow, fail.is_some())
    };
    assert_eq!(load("PreToolUse"), (vec![], true));
    assert_eq!(load("Stop"), (vec!["Bash".to_string()], false));
}

#[test]
fn invalid_managed_disable_all_is_ignored_alone() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("managed.json");
    std::fs::write(&path, r#"{"disableAllHooks": 1, "hooks": {"Stop": [{"hooks": [{"command": "x"}]}]}}"#).unwrap();
    let mut warnings = Vec::new();
    let parsed = read_managed(&path, false, &mut warnings).unwrap();
    assert!(parsed.failures.is_empty() && parsed.settings.hooks.hooks.contains_key("Stop"));
    assert_eq!(warnings.len(), 1, "{warnings:?}");
}
