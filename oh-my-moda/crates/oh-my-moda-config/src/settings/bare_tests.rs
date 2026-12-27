use super::tests::{ENV_LOCK, set_env_var};
use super::*;

/// FR-021-01：`--bare` / 環境變數啟用裸模式時，`Settings.bare` 被記錄（AC-021-01/04/05 的前置）。
#[test]
fn bare_flag_recorded() {
    let _guard = ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let saved_home = set_env_var("HOME", None);
    let tmp = tempfile::tempdir().unwrap();
    set_env_var("HOME", Some(tmp.path().to_str().unwrap()));
    let on = Settings::load_with_report_bare(false, true).settings;
    let off = Settings::load_with_report_bare(false, false).settings;
    assert!(on.bare, "bare=true 應記錄 settings.bare");
    assert!(!off.bare, "bare=false 應不記錄 settings.bare");
    set_env_var("HOME", saved_home.as_deref());
}

/// FR-021-02：bare=true 時，非 managed 層的 hooks 不執行（hook_policy scope 為 ManagedOnly）。
#[test]
fn bare_clears_non_managed_hooks() {
    let _guard = ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let saved_home = set_env_var("HOME", None);
    let tmp = tempfile::tempdir().unwrap();
    set_env_var("HOME", Some(tmp.path().to_str().unwrap()));
    let report = Settings::load_with_report_bare(false, true);
    assert!(report.settings.bare);
    // 沒有 managed 層時，scope 應為 ManagedOnly（所有非 managed hooks 停用）
    assert!(matches!(
        report.settings.hook_policy.scope(),
        crate::settings::hook_policy::HookScope::ManagedOnly(_)
    ));
    set_env_var("HOME", saved_home.as_deref());
}
