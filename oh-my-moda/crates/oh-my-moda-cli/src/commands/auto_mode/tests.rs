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
