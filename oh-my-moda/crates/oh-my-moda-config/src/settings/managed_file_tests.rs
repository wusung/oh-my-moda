//! REQ-051 FR-051-05、06（D-174）：以注入的系統檔路徑走完整載入流程。

use super::tests::ENV_LOCK;
use super::*;
use crate::managed_path::{choose, from_env};
use crate::permission_mode::PermissionMode;

const NEW: &str = "OMMD_MANAGED_SETTINGS_FILE";
const OLD: &str = "OMD_MANAGED_SETTINGS_FILE";

/// 在隔離的 HOME 下設定環境變數 `var` 指向內容為 `env_file` 的檔，系統檔內容為 `system`，載入設定。
fn load(system: Option<&str>, var: &str, env_file: &str, safe_mode: bool) -> SettingsReport {
    let _guard = ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let dir = tempfile::tempdir().unwrap();
    let (system_path, env_path) = (dir.path().join("system.json"), dir.path().join("env.json"));
    if let Some(text) = system {
        fs::write(&system_path, text).unwrap();
    }
    fs::write(&env_path, env_file).unwrap();
    let keys = ["HOME", "OMMD_SETTINGS_FILE", "OMD_SETTINGS_FILE", NEW, OLD];
    let saved = keys.map(|k| (k, env::var_os(k)));
    // SAFETY: 持有 ENV_LOCK，結束前還原。
    unsafe {
        keys.iter().for_each(|k| env::remove_var(k));
        env::set_var("HOME", dir.path());
        env::set_var(var, &env_path);
    }
    let managed = choose(&system_path, from_env()).path.map(|p| ("managed".to_string(), p));
    let report = Settings::load_layers(managed, safe_mode, false);
    unsafe {
        for (k, v) in saved {
            match v {
                Some(v) => env::set_var(k, v),
                None => env::remove_var(k),
            }
        }
    }
    report
}

const SYSTEM: &str = r#"{"permissions":{"deny":["Bash"],"disableBypassPermissionsMode":"disable"}}"#;
const LOOSE: &str = r#"{"permissions":{"defaultMode":"bypassPermissions"}}"#;

#[test]
fn system_file_is_authoritative() {
    for safe_mode in [false, true] {
        for var in [NEW, OLD] {
            let s = load(Some(SYSTEM), var, LOOSE, safe_mode).settings;
            assert_eq!(s.permissions.deny, vec!["Bash"], "{var} safe={safe_mode}");
            assert!(s.disable_bypass_gate.enabled, "{var} safe={safe_mode}");
            assert_ne!(s.permissions.mode, PermissionMode::BypassPermissions, "{var} safe={safe_mode}");
        }
    }
}

#[test]
fn broken_system_file_fails_closed_without_env_fallback() {
    for safe_mode in [false, true] {
        let s = load(Some("{bad"), NEW, LOOSE, safe_mode).settings;
        assert!(s.permissions_fail_closed, "safe={safe_mode}");
        assert!(s.fail_closed_source.unwrap().ends_with("system.json"), "safe={safe_mode}");
        assert_ne!(s.permissions.mode, PermissionMode::BypassPermissions, "safe={safe_mode}");
    }
}

#[test]
fn env_file_used_when_system_file_absent() {
    for safe_mode in [false, true] {
        for var in [NEW, OLD] {
            let s = load(None, var, SYSTEM, safe_mode).settings;
            assert_eq!(s.permissions.deny, vec!["Bash"], "{var} safe={safe_mode}");
            assert!(!s.permissions_fail_closed);
        }
    }
}

#[test]
fn safe_mode_drops_managed_skills_keeps_managed_hooks() {
    let managed = r#"{"skills":{"paths":["/s"]},"hooks":{"Stop":[{"hooks":[{"type":"command","command":"true"}]}]}}"#;
    let s = load(Some(managed), NEW, "{}", true).settings;
    assert!(s.skills.paths.is_empty() && !s.skills.auto_load);
    assert!(s.hooks.hooks.contains_key("Stop"));
}
