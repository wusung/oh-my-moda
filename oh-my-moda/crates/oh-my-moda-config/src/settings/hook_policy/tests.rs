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
            assert_eq!(evaluate(&switches(managed.clone()), &[("user", other)], false), want, "{managed} {other:?}");
        }
    }
}

/// 不合法的 `allowManagedHooksOnly` 仍從嚴求值，供不會中止的指令（如 `doctor`）使用。
#[test]
fn invalid_managed_only_is_restrictive() {
    for value in [json!("false"), json!(null), json!(0)] {
        let scope = evaluate(&switches(json!({"allowManagedHooksOnly": value})), &[], false);
        assert_eq!(scope, HookScope::ManagedOnly(RestrictedBy::AllowManagedHooksOnly));
    }
}

/// 同一層有多個檔時，專案層的 `false` 不擋住另一個專案檔的 `true`。
#[test]
fn project_false_counts_as_unset() {
    let scope = |others: &[(&str, Option<bool>)]| evaluate(&HookSwitches::default(), others, false);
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

/// managed 的 `disableAllHooks` 不合法時視為未設定：managed 的 hook 保留。
#[test]
fn invalid_managed_disable_all_keeps_managed_hooks() {
    for value in [json!("yes"), json!(null), json!(1)] {
        assert_eq!(evaluate(&switches(json!({"disableAllHooks": value})), &[], false), HookScope::All);
    }
}

/// 以使用者檔 `body` 載入，回傳（設定, fail-closed 來源, 警告）。
fn load_user(body: &Value) -> (Settings, Option<String>, Vec<String>) {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("user.json");
    std::fs::write(&path, body.to_string()).unwrap();
    let mut warnings = Vec::new();
    let (layer, fail, _) = merge_paths(vec![("user".into(), path)], &mut warnings, &mut Vec::new());
    (layer.unwrap().2, fail, warnings)
}

/// AC-167-14：同檔的 hooks 不載入，`permissions` 照常採用；有 PreToolUse 就 fail-closed，不論有沒有 `permissions`。
#[test]
fn invalid_disable_all_drops_the_hooks_of_that_file() {
    let groups = json!([{"hooks": [{"command": "x"}]}]);
    for value in [json!("MARK"), json!(null), json!(1)] {
        for permissions in [None, Some(json!({})), Some(json!({"allow": ["Read"], "deny": ["Bash"]}))] {
            for (event, groups, closed) in
                [("PreToolUse", &groups, true), ("PreToolUse", &json!([]), false), ("Stop", &groups, false)]
            {
                let mut body = json!({"disableAllHooks": value, "hooks": {event: groups}, "vim": {"enabled": true}});
                if let Some(p) = &permissions {
                    body["permissions"] = p.clone();
                }
                let (settings, fail, warnings) = load_user(&body);
                assert!(settings.hooks.hooks.is_empty(), "{body}");
                let has_rules = permissions.as_ref().is_some_and(|p| p.get("deny").is_some());
                assert_eq!(settings.permissions.deny, if has_rules { vec!["Bash"] } else { vec![] }, "{body}");
                assert_eq!(settings.permissions.allow, if has_rules { vec!["Read"] } else { vec![] }, "{body}");
                assert_eq!(fail.is_some(), closed, "{body}");
                assert!(fail.is_none_or(|f| f.contains("user.json") && f.contains(DISABLE_ALL)), "{body}");
                assert_eq!(warnings.len(), 1, "{warnings:?}");
                assert!(warnings[0].contains("user.json") && warnings[0].contains(DISABLE_ALL), "{warnings:?}");
                assert!(!warnings[0].contains("MARK"), "{warnings:?}");
            }
        }
    }
}

/// managed 的兩個鍵不是布林都使啟動失敗；其他設定與 hook 照常解析，警告只有一條且不回顯值。
#[test]
fn invalid_managed_switch_is_a_startup_error() {
    for key in [DISABLE_ALL, MANAGED_ONLY] {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("managed.json");
        let body = json!({key: "MARK", "hooks": {"PreToolUse": [{"hooks": [{"command": "x"}]}]}});
        std::fs::write(&path, body.to_string()).unwrap();
        let mut warnings = Vec::new();
        let parsed = read_managed(&path, false, &mut warnings).unwrap();
        assert!(parsed.failures.is_empty() && !parsed.fail_closed, "{key}: {:?}", parsed.failures);
        let mut layers = HookLayers::default();
        layers.add("managed", &path, &parsed.settings);
        let mut managed = Some(("managed".to_string(), path.clone(), parsed.settings, parsed.fallback));
        let policy = layers.apply(&mut managed, &mut None, &mut warnings, false);
        assert!(managed.unwrap().2.hooks.hooks.contains_key("PreToolUse"), "{key}");
        let error = policy.startup_error().unwrap();
        assert!(error.contains("managed.json") && error.contains(key) && !error.contains("MARK"), "{error}");
        assert_eq!(warnings, [error], "{key}");
    }

    /// FR-021-02／AC-021-01／AC-021-12：bare 模式下強制僅執行 managed hooks。
    #[test]
    fn bare_keeps_only_managed_hooks() {
        use HookScope::*;
        // 無 managed，bare → ManagedOnly（沒有 managed hook 可執行，等價全停）
        assert_eq!(evaluate(&HookSwitches::default(), &[], true), ManagedOnly(RestrictedBy::AllowManagedHooksOnly));
        // managed disableAllHooks=true，bare → Disabled（managed 也停）
        assert_eq!(
            evaluate(&switches(json!({"disableAllHooks": true})), &[], true),
            Disabled
        );
        // bare 優先：即使 user 設 disableAllHooks=true，bare 下非 managed 仍不執行
        assert_eq!(
            evaluate(&HookSwitches::default(), &[("user", Some(true))], true),
            ManagedOnly(RestrictedBy::AllowManagedHooksOnly)
        );
    }

    /// bare=true 時，managed disableAllHooks 仍優先（兩者皆停 → Disabled）。
    #[test]
    fn bare_managed_disable_all_wins() {
        assert_eq!(
            evaluate(&switches(json!({"disableAllHooks": true})), &[("user", Some(false))], true),
            HookScope::Disabled
        );
    }
}
