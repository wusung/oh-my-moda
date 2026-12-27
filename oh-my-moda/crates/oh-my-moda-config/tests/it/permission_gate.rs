//! REQ-173：disableBypassPermissionsMode／disableAutoMode 閘門經 `load_with_report` 實際載入設定檔的整合測試。
//! 獨立測試程序（env 變動不影響單元測試）；以 ENV_LOCK 串行化本檔各測試。

use oh_my_moda_config::permission_gate::{render_gate_lines, GateState};
use oh_my_moda_config::{PermissionMode, Settings, SettingsReport};
use std::sync::Mutex;
use crate::permission_gate;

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
    crate::isolated::isolated!();
    let r = load(r#"{"permissions":{"mode":"BypassPermissions","disableBypassPermissionsMode":"disable"}}"#, None);
    assert!(r.settings.disable_bypass_gate.enabled);
    assert_eq!(r.settings.disable_bypass_gate.key.as_deref(), Some("permissions.disableBypassPermissionsMode"));
    assert!(r.warnings.iter().any(|w| w.starts_with("permission-mode-gate key=permissions.disableBypassPermissionsMode")), "{:?}", r.warnings);
    assert!(!r.settings.disable_auto_gate.enabled);
}

#[test]
fn auto_gate_from_top_level_key_ac173_03() {
    crate::isolated::isolated!();
    let r = load(r#"{"disableAutoMode":"disable","permissions":{"mode":"Auto"}}"#, None);
    assert!(r.settings.disable_auto_gate.enabled);
    assert_eq!(r.settings.disable_auto_gate.key.as_deref(), Some("disableAutoMode"));
    assert!(r.warnings.iter().any(|w| w.contains("key=disableAutoMode") && w.contains("requested=Auto")), "{:?}", r.warnings);
    assert_eq!(r.settings.permissions.mode, PermissionMode::Auto, "mode 降級由 apply_gate 在 decide() 前處理");
}

#[test]
fn auto_gate_from_permissions_alias_ac173_03() {
    crate::isolated::isolated!();
    let r = load(r#"{"permissions":{"disableAutoMode":"disable"}}"#, None);
    assert!(r.settings.disable_auto_gate.enabled);
    assert_eq!(r.settings.disable_auto_gate.key.as_deref(), Some("permissions.disableAutoMode"));
}

#[test]
fn managed_layer_any_true_wins_ac173_02() {
    crate::isolated::isolated!();
    let r = load(r#"{"permissions":{"disableBypassPermissionsMode":false}}"#, Some(r#"{"permissions":{"disableBypassPermissionsMode":"disable"}}"#));
    assert!(r.settings.disable_bypass_gate.enabled, "file 層 false 不得解除 managed 層 disable");
    assert!(r.settings.disable_bypass_gate.source.as_deref().unwrap().ends_with("managed.json"));
}

#[test]
fn ambiguous_value_fail_closed_with_value_in_warning_ac173_05() {
    crate::isolated::isolated!();
    let r = load(r#"{"disableAutoMode":true}"#, None);
    assert!(r.settings.disable_auto_gate.enabled);
    assert!(r.warnings.iter().any(|w| w.contains("閘門鍵值 true") && w.contains("fail-closed")), "{:?}", r.warnings);
}

#[test]
fn absent_or_false_keeps_gates_off_ac173_08() {
    crate::isolated::isolated!();
    let r = load(r#"{"permissions":{"disableAutoMode":false}}"#, None);
    assert!(!r.settings.disable_bypass_gate.enabled);
    assert!(!r.settings.disable_auto_gate.enabled);
    assert!(!r.warnings.iter().any(|w| w.contains("閘門") || w.contains("permission-mode-gate")), "{:?}", r.warnings);
}

#[test]
fn render_gate_lines_ac173_10() {
    crate::isolated::isolated!();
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
    crate::isolated::isolated!();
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
    crate::isolated::isolated!();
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
    crate::isolated::isolated!();
    let r = load(r#"{"permissions":{"mode":"Manual"}}"#, Some(r#"{}"#));
    assert!(!r.settings.permissions.deny_instead_of_prompting);
    assert!(!r.settings.permissions_fail_closed);
}

#[test]
fn permissions_deny_instead_of_prompting_invalid_type_fail_closed() {
    crate::isolated::isolated!();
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

// ============================================================================
// D-175：閘門 any-true-wins 擴展至所有非 managed 層（project / local / user / custom）。
// file_layers 低→高：user → project → local → custom；eval_gate 由高到低反轉迭代，
// 任一層設 disable 即啟用，source 鎖定為實際啟用閘門的最高優先序檔案。
// ============================================================================

/// 以 cwd=proj、HOME=home 載入，支援專案層（ommd.json / .claude/settings.json /
/// .claude/settings.local.json）、使用者層（home/.ommd/settings.json、home/.claude/settings.json）
/// 與 managed。proj_files 與 user_files 的名稱相對於各自根目錄。
fn load_sandbox(
    proj_files: &[(&str, &str)],
    user_files: &[(&str, &str)],
    managed: Option<&str>,
) -> SettingsReport {
    let _guard = ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let sb = tempfile::tempdir().unwrap();
    let home = sb.path().join("home");
    let proj = sb.path().join("proj");
    std::fs::create_dir_all(home.join(".ommd")).unwrap();
    std::fs::create_dir_all(home.join(".claude")).unwrap();
    std::fs::create_dir_all(proj.join(".claude")).unwrap();
    std::fs::write(sb.path().join("managed.json"), managed.unwrap_or("{}")).unwrap();
    for (name, body) in proj_files {
        std::fs::write(proj.join(name), body).unwrap();
    }
    for (name, body) in user_files {
        std::fs::write(home.join(name), body).unwrap();
    }
    let old = std::env::current_dir().unwrap();
    unsafe {
        std::env::set_var("HOME", &home);
        std::env::set_var("OMMD_MANAGED_SETTINGS_FILE", sb.path().join("managed.json"));
        for k in ["OMMD_SETTINGS_FILE", "OMD_SETTINGS_FILE", "OMMD_SETTING_SOURCES"] {
            std::env::remove_var(k);
        }
        std::env::set_current_dir(proj).unwrap();
    }
    let report = Settings::load_with_report(false);
    let _ = std::env::set_current_dir(&old);
    report
}

fn bypass_body(value: &str) -> String {
    format!(r#"{{"permissions":{{"disableBypassPermissionsMode":{}}}}}"#, value)
}

fn auto_body(value: &str) -> String {
    format!(r#"{{"disableAutoMode":{}}}"#, value)
}

/// AC：專案層 ommd.json disable 與使用者層 false 並存 → 閘門啟用，source 為 ommd.json。
#[test]
fn bypass_project_disable_user_false_d175() {
    crate::isolated::isolated!();
    let r = load_sandbox(
        &[("ommd.json", &bypass_body("\"disable\""))],
        &[(".ommd/settings.json", &bypass_body("false"))],
        None,
    );
    assert!(r.settings.disable_bypass_gate.enabled, "project disable + user false：閘門應啟用");
    assert!(
        r.settings
            .disable_bypass_gate
            .source
            .as_deref()
            .unwrap()
            .ends_with("ommd.json"),
        "source 應為 ommd.json：{:?}",
        r.settings.disable_bypass_gate.source
    );
}

/// AC：使用者層 disable 與專案層 false 並存 → 閘門啟用（project false 不得解除 user disable），source 為使用者檔。
#[test]
fn bypass_user_disable_project_false_d175() {
    crate::isolated::isolated!();
    let r = load_sandbox(
        &[("ommd.json", &bypass_body("false"))],
        &[(".ommd/settings.json", &bypass_body("\"disable\""))],
        None,
    );
    assert!(
        r.settings.disable_bypass_gate.enabled,
        "user disable + project false：閘門應啟用（project false 不得解除 user disable）"
    );
    assert!(
        r.settings
            .disable_bypass_gate
            .source
            .as_deref()
            .unwrap()
            .ends_with(".ommd/settings.json"),
        "source 應為使用者層：{:?}",
        r.settings.disable_bypass_gate.source
    );
}

/// AC：兩層皆 disable → 閘門啟用，source 為較高優先序的 project 層（ommd.json）。
#[test]
fn bypass_both_disable_source_higher_priority_d175() {
    crate::isolated::isolated!();
    let r = load_sandbox(
        &[("ommd.json", &bypass_body("\"disable\""))],
        &[(".ommd/settings.json", &bypass_body("\"disable\""))],
        None,
    );
    assert!(r.settings.disable_bypass_gate.enabled);
    assert!(
        r.settings
            .disable_bypass_gate
            .source
            .as_deref()
            .unwrap()
            .ends_with("ommd.json"),
        "兩層皆 disable 時 source 應為較高優先序的 ommd.json：{:?}",
        r.settings.disable_bypass_gate.source
    );
}

/// AC：兩層皆 false → 閘門不啟用，無閘門警告。
#[test]
fn bypass_both_false_off_d175() {
    crate::isolated::isolated!();
    let r = load_sandbox(
        &[("ommd.json", &bypass_body("false"))],
        &[(".ommd/settings.json", &bypass_body("false"))],
        None,
    );
    assert!(!r.settings.disable_bypass_gate.enabled, "兩層 false：閘門不應啟用");
    assert!(
        !r.warnings
            .iter()
            .any(|w| w.contains("閘門") || w.contains("permission-mode-gate")),
        "兩層 false 不得產生閘門警告：{:?}",
        r.warnings
    );
}

/// AC：managed disable 與 project false 並存 → 閘門啟用，source 為 managed。
#[test]
fn bypass_managed_disable_project_false_d175() {
    crate::isolated::isolated!();
    let r = load_sandbox(
        &[("ommd.json", &bypass_body("false"))],
        &[],
        Some(r#"{"permissions":{"disableBypassPermissionsMode":"disable"}}"#),
    );
    assert!(
        r.settings.disable_bypass_gate.enabled,
        "managed disable + project false：閘門應啟用"
    );
    assert!(
        r.settings
            .disable_bypass_gate
            .source
            .as_deref()
            .unwrap()
            .ends_with("managed.json"),
        "source 應為 managed：{:?}",
        r.settings.disable_bypass_gate.source
    );
}

/// AC：managed false 與 project disable 並存 → 閘門啟用，source 為 project（managed false 不得解除）。
#[test]
fn bypass_managed_false_project_disable_d175() {
    crate::isolated::isolated!();
    let r = load_sandbox(
        &[("ommd.json", &bypass_body("\"disable\""))],
        &[],
        Some(r#"{"permissions":{"disableBypassPermissionsMode":false}}"#),
    );
    assert!(
        r.settings.disable_bypass_gate.enabled,
        "managed false + project disable：閘門應啟用（managed false 不得解除 project disable）"
    );
    assert!(
        r.settings
            .disable_bypass_gate
            .source
            .as_deref()
            .unwrap()
            .ends_with("ommd.json"),
        "source 應為 project（ommd.json）：{:?}",
        r.settings.disable_bypass_gate.source
    );
}

/// AC：bypass 閘門啟用時，要求 BypassPermissions 會產生閘門警告（於 decide() 由 apply_gate 降級 Manual，
/// 需核准的 Bash 不會靜默執行）。以使用者層設 mode（project 層 mode 會被 D-117 移除）。
#[test]
fn bypass_gate_warns_on_bypass_permissions_request_d175() {
    crate::isolated::isolated!();
    let r = load_sandbox(
        &[("ommd.json", r#"{"permissions":{"disableBypassPermissionsMode":"disable"}}"#)],
        &[(".ommd/settings.json", r#"{"permissions":{"mode":"BypassPermissions"}}"#)],
        None,
    );
    assert_eq!(
        r.settings.permissions.mode,
        PermissionMode::BypassPermissions,
        "使用者層 mode 保留"
    );
    assert!(r.settings.disable_bypass_gate.enabled, "專案層閘門應啟用");
    assert!(
        r.warnings
            .iter()
            .any(|w| w.contains("key=permissions.disableBypassPermissionsMode") && w.contains("requested=BypassPermissions")),
        "應有 bypass 閘門警告：{:?}",
        r.warnings
    );
}

/// AC：auto 閘門（disableAutoMode）跨 project 與 local 層 any-true-wins。
#[test]
fn auto_project_disable_local_false_d175() {
    crate::isolated::isolated!();
    let r = load_sandbox(
        &[("ommd.json", r#"{"disableAutoMode":"disable","permissions":{"mode":"Auto"}}"#)],
        &[(".claude/settings.local.json", r#"{"disableAutoMode":false}"#)],
        None,
    );
    assert!(
        r.settings.disable_auto_gate.enabled,
        "project disableAutoMode + local false：閘門應啟用"
    );
    assert_eq!(
        r.settings.permissions.mode,
        PermissionMode::Manual,
        "auto 閘門啟用時 mode 必須降級 Manual"
    );
    assert!(
        r.settings
            .disable_auto_gate
            .source
            .as_deref()
            .unwrap()
            .ends_with("ommd.json"),
        "source 應為 ommd.json：{:?}",
        r.settings.disable_auto_gate.source
    );
}

/// AC：auto 閘門使用者層 disable 與專案層 false → 啟用，source 為使用者層。
#[test]
fn auto_user_disable_project_false_d175() {
    crate::isolated::isolated!();
    let r = load_sandbox(
        &[("ommd.json", r#"{"disableAutoMode":false,"permissions":{"mode":"Auto"}}"#)],
        &[(".claude/settings.json", r#"{"disableAutoMode":"disable"}"#)],
        None,
    );
    assert!(
        r.settings.disable_auto_gate.enabled,
        "user disableAutoMode + project false：閘門應啟用（project false 不得解除）"
    );
    assert!(
        r.settings
            .disable_auto_gate
            .source
            .as_deref()
            .unwrap()
            .ends_with(".claude/settings.json"),
        "source 應為使用者層 .claude/settings.json：{:?}",
        r.settings.disable_auto_gate.source
    );
}

/// AC：auto 閘門從 permissions.disableAutoMode 別名鍵（project 層）啟用。
#[test]
fn auto_permissions_alias_project_layer_d175() {
    crate::isolated::isolated!();
    let r = load_sandbox(
        &[("ommd.json", r#"{"permissions":{"disableAutoMode":"disable","mode":"Auto"}}"#)],
        &[],
        None,
    );
    assert!(
        r.settings.disable_auto_gate.enabled,
        "permissions.disableAutoMode（project）應啟用 auto 閘門"
    );
    assert_eq!(
        r.settings.disable_auto_gate.key.as_deref(),
        Some("permissions.disableAutoMode"),
        "key 應為 permissions.disableAutoMode"
    );
}

/// AC：全部未設或全為 false 時行為不變（閘門關閉、無警告、mode 保持預設）。
#[test]
fn all_false_or_absent_behavior_unchanged_d175() {
    crate::isolated::isolated!();
    let r = load_sandbox(
        &[("ommd.json", r#"{"permissions":{"disableBypassPermissionsMode":false,"disableAutoMode":false}}"#)],
        &[(".ommd/settings.json", r#"{"permissions":{"disableBypassPermissionsMode":false}}"#)],
        Some(r#"{"permissions":{"disableBypassPermissionsMode":false}}"#),
    );
    assert!(!r.settings.disable_bypass_gate.enabled);
    assert!(!r.settings.disable_auto_gate.enabled);
    assert!(
        !r.warnings
            .iter()
            .any(|w| w.contains("閘門") || w.contains("permission-mode-gate")),
        "全 false 不得產生閘門警告：{:?}",
        r.warnings
    );
    assert_eq!(r.settings.permissions.mode, PermissionMode::Manual, "未設 mode 時保持預設 Manual");
}

/// AC：--settings（custom 層）source 指向該檔；managed 優先於 custom。
#[test]
fn bypass_custom_layer_source_and_managed_priority_d175() {
    crate::isolated::isolated!();
    // custom（--settings）alone → source 為該檔
    let r = load(r#"{"permissions":{"disableBypassPermissionsMode":"disable"}}"#, None);
    assert!(r.settings.disable_bypass_gate.enabled);
    assert!(
        r.settings
            .disable_bypass_gate
            .source
            .as_deref()
            .unwrap()
            .ends_with("settings.json"),
        "custom 層 source 應為 --settings 檔：{:?}",
        r.settings.disable_bypass_gate.source
    );
    // managed disable + custom false → source 為 managed
    let r = load(
        r#"{"permissions":{"disableBypassPermissionsMode":false}}"#,
        Some(r#"{"permissions":{"disableBypassPermissionsMode":"disable"}}"#),
    );
    assert!(r.settings.disable_bypass_gate.enabled);
    assert!(
        r.settings
            .disable_bypass_gate
            .source
            .as_deref()
            .unwrap()
            .ends_with("managed.json"),
        "managed 優先於 custom，source 應為 managed.json：{:?}",
        r.settings.disable_bypass_gate.source
    );
}
