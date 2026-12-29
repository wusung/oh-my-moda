//! D-058：權限模式值接受 Claude Code camelCase；`permissions.defaultMode` 與 `permissions.mode` 皆接受。
//! 經 `load_with_report` 實際載入暫存設定檔；以 ENV_LOCK 串行化本檔各測試。

use oh_my_moda_config::{PermissionMode, Settings, SettingsReport};
use std::sync::Mutex;

static ENV_LOCK: Mutex<()> = Mutex::new(());

fn load(file: &str) -> SettingsReport {
    let _guard = ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let dir = tempfile::tempdir().unwrap();
    let home = dir.path().join("home");
    std::fs::create_dir_all(&home).unwrap();
    let path = dir.path().join("settings.json");
    std::fs::write(&path, file).unwrap();
    unsafe {
        std::env::set_var("HOME", &home);
        std::env::set_var("OMMD_SETTINGS_FILE", &path);
        std::env::remove_var("OMD_SETTINGS_FILE");
        std::env::remove_var("OMD_MANAGED_SETTINGS_FILE");
        let managed = dir.path().join("managed.json");
        std::fs::write(&managed, "{}").unwrap();
        std::env::set_var("OMMD_MANAGED_SETTINGS_FILE", &managed);
    }
    Settings::load_with_report(false)
}

fn mode_of(key: &str, value: &str) -> SettingsReport {
    load(&format!(r#"{{"permissions":{{"{key}":"{value}"}}}}"#))
}

const CAMEL: [(&str, PermissionMode); 6] = [
    ("default", PermissionMode::Manual),
    ("acceptEdits", PermissionMode::AcceptEdits),
    ("plan", PermissionMode::Plan),
    ("bypassPermissions", PermissionMode::BypassPermissions),
    ("dontAsk", PermissionMode::DontAsk),
    ("auto", PermissionMode::Auto),
];

#[test]
fn a_camel_case_values_parse() {
    crate::isolated::isolated!();
    for (v, want) in CAMEL {
        let r = mode_of("defaultMode", v);
        assert!(r.warnings.is_empty(), "{v}: warnings={:?}", r.warnings);
        assert_eq!(r.settings.permissions.mode, want, "{v}");
    }
}

#[test]
fn b_legacy_pascal_case_values_still_parse() {
    crate::isolated::isolated!();
    let legacy = [
        ("Manual", PermissionMode::Manual),
        ("Plan", PermissionMode::Plan),
        ("Accept", PermissionMode::AcceptEdits),
        ("AcceptEdits", PermissionMode::AcceptEdits),
        ("Auto", PermissionMode::Auto),
        ("BypassPermissions", PermissionMode::BypassPermissions),
        ("DontAsk", PermissionMode::DontAsk),
    ];
    for (v, want) in legacy {
        let r = mode_of("mode", v);
        assert!(r.warnings.len() == 1 && r.warnings[0].contains("已棄用"), "{v}: warnings={:?}", r.warnings); // SA-307
        assert_eq!(r.settings.permissions.mode, want, "{v}");
    }
}

#[test]
fn c_default_mode_and_mode_keys_both_accepted() {
    crate::isolated::isolated!();
    let r = mode_of("defaultMode", "acceptEdits");
    assert!(r.warnings.is_empty(), "warnings={:?}", r.warnings);
    assert_eq!(r.settings.permissions.mode, PermissionMode::AcceptEdits);
    let r = mode_of("mode", "plan");
    assert_eq!(r.settings.permissions.mode, PermissionMode::Plan);
    // 兩者並存：以 Claude Code 鍵名 defaultMode 為準
    let r = load(r#"{"permissions":{"mode":"plan","defaultMode":"dontAsk"}}"#);
    assert_eq!(r.warnings.len(), 1, "warnings={:?}", r.warnings); // SA-307：舊鍵警告一次
    assert_eq!(r.settings.permissions.mode, PermissionMode::DontAsk);
}

#[test]
fn d_invalid_value_errors_with_valid_values() {
    crate::isolated::isolated!();
    let err = PermissionMode::from_str_value("yolo").unwrap_err();
    for v in ["default", "acceptEdits", "plan", "bypassPermissions", "dontAsk", "auto"] {
        assert!(err.contains(&format!("'{v}'")), "missing {v}: {err}");
    }
    let r = mode_of("mode", "yolo");
    let joined = r.warnings.join("\n");
    assert!(joined.contains("permissions"), "invalid value must be reported: {joined}");
    assert!(joined.contains("bypassPermissions"), "issues should list valid values: {joined}");
}

#[test]
fn e_cli_value_parser_accepts_bypass_permissions() {
    crate::isolated::isolated!();
    // ommd `--permission-mode` 的 value_parser（args.rs parse_permission_mode）直接委派 from_str_value。
    assert_eq!(PermissionMode::from_str_value("bypassPermissions"), Ok(PermissionMode::BypassPermissions));
    assert_eq!(PermissionMode::from_str_value("manual"), Ok(PermissionMode::Manual));
    assert_eq!(PermissionMode::from_str_value("accept"), Ok(PermissionMode::AcceptEdits));
}

#[test]
fn serialize_outputs_camel_case() {
    crate::isolated::isolated!();
    for (v, mode) in CAMEL {
        assert_eq!(serde_json::to_value(mode).unwrap(), serde_json::json!(v));
    }
    assert_eq!(serde_json::to_value(PermissionMode::Accept).unwrap(), serde_json::json!("accept"));
}
