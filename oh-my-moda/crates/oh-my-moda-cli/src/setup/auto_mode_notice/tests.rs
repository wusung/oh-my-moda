use super::*;

fn settings(mode: PermissionMode, prompts: PermissionPrompts) -> Settings {
    let mut s = Settings::default();
    s.permissions.mode = mode;
    s.permissions.prompts = prompts;
    s
}

#[test]
fn d070_notice_only_for_auto_mode_without_explicit_prompts_auto() {
    assert!(needs_notice(&settings(PermissionMode::Auto, PermissionPrompts::User)));
    assert!(needs_notice(&settings(PermissionMode::Auto, PermissionPrompts::Deny)));
    assert!(!needs_notice(&settings(PermissionMode::Auto, PermissionPrompts::Auto)));
    assert!(!needs_notice(&settings(PermissionMode::Manual, PermissionPrompts::User)));
}

#[test]
fn d070_notice_text_is_truthful() {
    assert!(AUTO_MODE_CLASSIFIER_NOTICE.contains("permission classifier"));
    assert!(!AUTO_MODE_CLASSIFIER_NOTICE.contains("auto-approved"));
    assert!(AUTO_MODE_CLASSIFIER_NOTICE.contains("bypassPermissions") && AUTO_MODE_CLASSIFIER_NOTICE.contains("acceptEdits"));
}

#[test]
fn d070_cli_permission_mode_applied_before_notice() {
    let mut s = settings(PermissionMode::Manual, PermissionPrompts::User);
    let mut warnings = Vec::new();
    apply_mode_with_notice(&mut s, Some(PermissionMode::Auto), &mut warnings);
    assert_eq!(s.permissions.mode, PermissionMode::Auto);
    assert!(needs_notice(&s));
}

#[test]
fn d070_cli_bypass_overrides_settings_auto_no_notice() {
    let mut s = settings(PermissionMode::Auto, PermissionPrompts::User);
    let mut warnings = Vec::new();
    apply_mode_with_notice(&mut s, Some(PermissionMode::BypassPermissions), &mut warnings);
    assert!(!needs_notice(&s));
    assert!(warnings.is_empty());
}

#[test]
fn d397_absent_mode_none_preserves_default_mode() {
    // 沒有背景紀錄、沒帶 --permission-mode：mode 原樣傳遞，None 不覆蓋 defaultMode
    let mut s = settings(PermissionMode::AcceptEdits, PermissionPrompts::User);
    let mut warnings = Vec::new();
    apply_mode_with_notice(&mut s, None, &mut warnings);
    assert_eq!(s.permissions.mode, PermissionMode::AcceptEdits);
}
