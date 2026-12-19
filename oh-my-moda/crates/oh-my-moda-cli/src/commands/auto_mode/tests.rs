use super::{effective, filter_by_label};
use oh_my_moda_config::settings::{default_auto_mode_settings, AutoModeRule, AutoModeSettings};

/// AC-067-01 邏輯：使用者未設定任何 autoMode 時，effective 必須等於內建預設。
#[test]
fn effective_uses_defaults_when_user_has_no_auto_mode() {
    let user = AutoModeSettings::default();
    let defaults = default_auto_mode_settings();
    assert_eq!(effective(&user, &defaults), defaults);
}

/// AC-067-02 邏輯：使用者自訂的 allow 規則以使用者值為準，其餘類別仍以預設填充。
#[test]
fn effective_keeps_user_allow_and_defaults_elsewhere() {
    let mut user = AutoModeSettings::default();
    user.allow = Some(vec![AutoModeRule {
        label: "custom:bash-ls".to_string(),
        description: Some("自訂唯讀 ls".to_string()),
        tool: "bash".to_string(),
        pattern: Some("ls *".to_string()),
    }]);
    let defaults = default_auto_mode_settings();
    let eff = effective(&user, &defaults);

    assert_eq!(eff.environment, defaults.environment);
    assert_eq!(eff.allow, user.allow);
    assert_eq!(eff.soft_deny, defaults.soft_deny);
    assert_eq!(eff.hard_deny, defaults.hard_deny);
}

/// AC-067-03 邏輯：--label 僅保留 label 以該前綴開頭（不分大小寫）的規則。
#[test]
fn filter_by_label_keeps_case_insensitive_prefix_only() {
    let defaults = default_auto_mode_settings();
    let filtered = filter_by_label(&defaults, "bash");

    assert!(filtered.environment.unwrap().is_empty()); // env:workdir 被移除
    let allow = filtered.allow.unwrap();
    assert_eq!(allow.len(), 1); // 只有 bash:read-only，fs:read 被移除
    assert_eq!(allow[0].label, "bash:read-only");
    assert_eq!(filtered.soft_deny.unwrap()[0].label, "bash:destructive");
    assert_eq!(filtered.hard_deny.unwrap()[0].label, "bash:rm-rf");
}

/// 前綴比對不分大小寫："BASH" 與 "bash" 保留相同規則。
#[test]
fn filter_by_label_uppercase_prefix_matches_same_as_lowercase() {
    let defaults = default_auto_mode_settings();
    let total = |filtered: &AutoModeSettings| -> usize {
        filtered.environment.as_ref().map(|v| v.len()).unwrap_or(0)
            + filtered.allow.as_ref().map(|v| v.len()).unwrap_or(0)
            + filtered.soft_deny.as_ref().map(|v| v.len()).unwrap_or(0)
            + filtered.hard_deny.as_ref().map(|v| v.len()).unwrap_or(0)
    };
    assert_eq!(total(&filter_by_label(&defaults, "BASH")), 3);
    assert_eq!(total(&filter_by_label(&defaults, "bash")), 3);
}

/// AC-067-02 全面：使用者四類皆自訂時，effective 完全採用使用者值，不落回預設。
#[test]
fn effective_all_user_overrides_use_user_values() {
    let mut user = AutoModeSettings::default();
    user.environment = Some(vec![AutoModeRule {
        label: "user:env".to_string(),
        description: None,
        tool: "bash".to_string(),
        pattern: None,
    }]);
    user.allow = Some(vec![AutoModeRule {
        label: "custom:bash-ls".to_string(),
        description: Some("自訂唯讀 ls".to_string()),
        tool: "bash".to_string(),
        pattern: Some("ls *".to_string()),
    }]);
    user.soft_deny = Some(vec![AutoModeRule {
        label: "user:soft".to_string(),
        description: None,
        tool: "bash".to_string(),
        pattern: None,
    }]);
    user.hard_deny = Some(vec![AutoModeRule {
        label: "user:hard".to_string(),
        description: None,
        tool: "bash".to_string(),
        pattern: None,
    }]);
    let defaults = default_auto_mode_settings();
    let eff = effective(&user, &defaults);
    assert_eq!(eff.environment, user.environment);
    assert_eq!(eff.allow, user.allow);
    assert_eq!(eff.soft_deny, user.soft_deny);
    assert_eq!(eff.hard_deny, user.hard_deny);
    assert_ne!(eff, defaults);
}

/// AC-067-03 邊界：--label 前綴未匹配任何規則，各類別皆為空陣列（鍵仍存在）。
#[test]
fn filter_by_label_unmatched_prefix_yields_empty_categories() {
    let defaults = default_auto_mode_settings();
    let filtered = filter_by_label(&defaults, "zzz-no-such-prefix");
    assert_eq!(filtered.environment.as_ref().map(|v| v.len()), Some(0));
    assert_eq!(filtered.allow.as_ref().map(|v| v.len()), Some(0));
    assert_eq!(filtered.soft_deny.as_ref().map(|v| v.len()), Some(0));
    assert_eq!(filtered.hard_deny.as_ref().map(|v| v.len()), Some(0));
}

/// reset 環境變數互斥鎖：OMMD_SETTINGS_FILE 為程序全域，與同 binary 其他測試並行時需串列化。
static RESET_ENV_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

/// AC-067-05：設定檔不存在時，reset -y 為無害 no-op，不建立檔案，退出碼 0。
#[test]
fn reset_noop_when_settings_file_missing() {
    let _guard = RESET_ENV_LOCK.lock().unwrap();
    let temp = std::env::temp_dir().join(format!(
        "ommd-test-reset-missing-{}.json",
        std::process::id()
    ));
    unsafe { std::env::set_var("OMMD_SETTINGS_FILE", &temp) };
    assert!(!temp.exists());
    let result = super::reset::run(super::reset::ResetArgs { yes: true });
    assert!(result.is_ok());
    assert!(!temp.exists());
    unsafe { std::env::remove_var("OMMD_SETTINGS_FILE") };
}

/// AC-067-05：設定檔無 autoMode 區段時，reset -y 不修改檔案內容，退出碼 0。
#[test]
fn reset_noop_when_no_automode_section() {
    let _guard = RESET_ENV_LOCK.lock().unwrap();
    let temp = std::env::temp_dir().join(format!(
        "ommd-test-reset-noautomode-{}.json",
        std::process::id()
    ));
    unsafe { std::env::set_var("OMMD_SETTINGS_FILE", &temp) };
    std::fs::write(&temp, r#"{ "otherKey": 1 }"#).unwrap();
    let before = std::fs::read_to_string(&temp).unwrap();
    let result = super::reset::run(super::reset::ResetArgs { yes: true });
    assert!(result.is_ok());
    let after = std::fs::read_to_string(&temp).unwrap();
    assert_eq!(before, after);
    unsafe { std::env::remove_var("OMMD_SETTINGS_FILE") };
    let _ = std::fs::remove_file(&temp);
}

/// AC-067-04：有 autoMode 區段且未給 -y，非互動環境必須拒絕執行，不得靜默刪除設定。
#[test]
fn reset_require_yes_in_non_interactive() {
    let _guard = RESET_ENV_LOCK.lock().unwrap();
    let temp = std::env::temp_dir().join(format!(
        "ommd-test-reset-require-yes-{}.json",
        std::process::id()
    ));
    unsafe { std::env::set_var("OMMD_SETTINGS_FILE", &temp) };
    std::fs::write(&temp, r#"{ "autoMode": {} }"#).unwrap();
    let result = super::reset::run(super::reset::ResetArgs { yes: false });
    assert!(result.is_err());
    let after = std::fs::read_to_string(&temp).unwrap();
    assert_eq!(r#"{ "autoMode": {} }"#, after);
    unsafe { std::env::remove_var("OMMD_SETTINGS_FILE") };
    let _ = std::fs::remove_file(&temp);
}
