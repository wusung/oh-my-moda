//! REQ-173：disableBypassPermissionsMode／disableAutoMode 閘門經 `load_with_report` 實際載入設定檔的整合測試。
//! 獨立測試程序（env 變動不影響單元測試）；以 ENV_LOCK 串行化本檔各測試。

use oh_my_moda_config::permission_gate::{render_gate_lines, GateState};
use oh_my_moda_config::{PermissionMode, Settings, SettingsReport};
use std::sync::Mutex;

static ENV_LOCK: Mutex<()> = Mutex::new(());

/// 以暫存 HOME／settings 檔（可選 managed 檔）載入設定。
fn load(file: &str, managed: Option<&str>) -> SettingsReport {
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
        match managed {
            Some(m) => {
                let mpath = dir.path().join("managed.json");
                std::fs::write(&mpath, m).unwrap();
                std::env::set_var("OMMD_MANAGED_SETTINGS_FILE", &mpath);
            }
            None => std::env::set_var("OMMD_MANAGED_SETTINGS_FILE", dir.path().join("absent.json")),
        }
    }
    Settings::load_with_report(false)
}

#[test]
fn bypass_gate_from_camel_case_key_ac173_01() {
    let r = load(r#"{"permissions":{"mode":"BypassPermissions","disableBypassPermissionsMode":"disable"}}"#, None);
    assert!(r.settings.disable_bypass_gate.enabled);
    assert_eq!(r.settings.disable_bypass_gate.key.as_deref(), Some("permissions.disableBypassPermissionsMode"));
    assert!(r.warnings.iter().any(|w| w.starts_with("permission-mode-gate key=permissions.disableBypassPermissionsMode")), "{:?}", r.warnings);
    assert!(!r.settings.disable_auto_gate.enabled);
}

#[test]
fn auto_gate_from_top_level_key_ac173_03() {
    let r = load(r#"{"disableAutoMode":"disable","permissions":{"mode":"Auto"}}"#, None);
    assert!(r.settings.disable_auto_gate.enabled);
    assert_eq!(r.settings.disable_auto_gate.key.as_deref(), Some("disableAutoMode"));
    assert!(r.warnings.iter().any(|w| w.contains("key=disableAutoMode") && w.contains("requested=Auto")), "{:?}", r.warnings);
    assert_eq!(r.settings.permissions.mode, PermissionMode::Auto, "mode 降級由 apply_gate 在 decide() 前處理");
}

#[test]
fn auto_gate_from_permissions_alias_ac173_03() {
    let r = load(r#"{"permissions":{"disableAutoMode":"disable"}}"#, None);
    assert!(r.settings.disable_auto_gate.enabled);
    assert_eq!(r.settings.disable_auto_gate.key.as_deref(), Some("permissions.disableAutoMode"));
}

#[test]
fn managed_layer_any_true_wins_ac173_02() {
    let r = load(r#"{"permissions":{"disableBypassPermissionsMode":false}}"#, Some(r#"{"permissions":{"disableBypassPermissionsMode":"disable"}}"#));
    assert!(r.settings.disable_bypass_gate.enabled, "file 層 false 不得解除 managed 層 disable");
    assert!(r.settings.disable_bypass_gate.source.as_deref().unwrap().ends_with("managed.json"));
}

#[test]
fn ambiguous_value_fail_closed_with_value_in_warning_ac173_05() {
    let r = load(r#"{"disableAutoMode":true}"#, None);
    assert!(r.settings.disable_auto_gate.enabled);
    assert!(r.warnings.iter().any(|w| w.contains("閘門鍵值 true") && w.contains("fail-closed")), "{:?}", r.warnings);
}

#[test]
fn absent_or_false_keeps_gates_off_ac173_08() {
    let r = load(r#"{"permissions":{"disableAutoMode":false}}"#, None);
    assert!(!r.settings.disable_bypass_gate.enabled);
    assert!(!r.settings.disable_auto_gate.enabled);
    assert!(!r.warnings.iter().any(|w| w.contains("閘門") || w.contains("permission-mode-gate")), "{:?}", r.warnings);
}

#[test]
fn render_gate_lines_ac173_10() {
    let on = GateState { enabled: true, source: Some("/etc/m.json".into()), key: Some("disableAutoMode".into()) };
    let out = render_gate_lines(&GateState::default(), &on);
    assert_eq!(out, "閘門 disableBypassPermissionsMode：未啟用\n閘門 disableAutoMode：啟用（來源：/etc/m.json）\n");
}

fn gate_lines(r: &SettingsReport) -> Vec<&String> {
    r.warnings.iter().filter(|w| w.starts_with("permission-mode-gate")).collect()
}

/// AC-173-13：設定檔 `prompts: auto` 被 bypass 閘門擋下時有一行警告；同時要求 BypassPermissions 仍只有一行。
#[test]
fn prompts_auto_warns_once_ac173_13() {
    let r = load(r#"{"permissions":{"prompts":"auto","disableBypassPermissionsMode":"disable"}}"#, None);
    let g = gate_lines(&r);
    assert_eq!(g.len(), 1, "{:?}", r.warnings);
    assert!(g[0].contains("requested=prompts:auto fallback=Manual"), "{g:?}");
    let r = load(r#"{"permissions":{"mode":"BypassPermissions","prompts":"auto","disableBypassPermissionsMode":"disable"}}"#, None);
    let g = gate_lines(&r);
    assert_eq!(g.len(), 1, "{:?}", r.warnings);
    assert!(g[0].contains("requested=BypassPermissions"), "{g:?}");
    let r = load(r#"{"permissions":{"prompts":"auto","disableAutoMode":"disable"}}"#, None);
    assert!(gate_lines(&r).is_empty(), "prompts: auto 只受 bypass 閘門約束：{:?}", r.warnings);
}

/// REQ-128 `permissions.denyInsteadOfPrompting`：設定載入層面。
#[test]
fn permissions_deny_instead_of_prompting_true_is_parsed() {
    let r = load(
        r#"{"permissions":{"mode":"Manual","denyInsteadOfPrompting":true}}"#,
        Some(r#"{}"#),
    );
    assert!(
        r.settings.permissions.deny_instead_of_prompting,
        "permissions.denyInsteadOfPrompting 應被解析為 true：{:?}",
        r.settings
    );
    assert!(
        !r.settings.permissions_fail_closed,
        "denyInsteadOfPrompting=true 不得導致 fail-closed：{:?}",
        r.settings.fail_closed_source
    );
    assert!(
        r.warnings
            .iter()
            .all(|w| !w.contains("denyInsteadOfPrompting")),
        "denyInsteadOfPrompting=true 不得產生載入警告：{:?}",
        r.warnings
    );
}

#[test]
fn permissions_deny_instead_of_prompting_absent_defaults_false() {
    let r = load(r#"{"permissions":{"mode":"Manual"}}"#, Some(r#"{}"#));
    assert!(!r.settings.permissions.deny_instead_of_prompting);
    assert!(!r.settings.permissions_fail_closed);
}

#[test]
fn permissions_deny_instead_of_prompting_invalid_type_fail_closed() {
    // AC-128-05：非布林 denyInsteadOfPrompting 必須在載入階段明確報錯，不得靜默接受。
    let r = load(r#"{"permissions":{"denyInsteadOfPrompting":"yes"}}"#, None);
    assert!(
        r.settings.permissions_fail_closed,
        "非布林 denyInsteadOfPrompting 必須使權限區段失敗並 fail-closed：{:?}",
        r.settings.fail_closed_source
    );
    assert!(
        r.warnings
            .iter()
            .any(|w| w.contains("permissions") && w.contains("fail-closed")),
        "載入階段須明確回報錯誤：{:?}",
        r.warnings
    );
    assert!(
        !r.settings.permissions.deny_instead_of_prompting,
        "denyInsteadOfPrompting 不得被靜默接受為 true"
    );
}
