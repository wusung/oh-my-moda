//! SA-307（REQ-289 OQ-1、OQ-2）：設定檔中權限模式的舊寫法照常生效，每個檔案警告一行。

use oh_my_moda_config::{PermissionMode, Settings, SettingsReport};

/// `user` 為使用者層設定，`managed` 為 managed 設定。
fn load(user: &str, managed: &str) -> SettingsReport {
    let dir = tempfile::tempdir().unwrap();
    let home = dir.path().join("home");
    std::fs::create_dir_all(&home).unwrap();
    let (settings, policy) = (dir.path().join("settings.json"), dir.path().join("managed.json"));
    std::fs::write(&settings, user).unwrap();
    std::fs::write(&policy, managed).unwrap();
    unsafe {
        std::env::set_var("HOME", &home);
        std::env::set_var("OMMD_SETTINGS_FILE", &settings);
        std::env::set_var("OMMD_MANAGED_SETTINGS_FILE", &policy);
    }
    Settings::load_with_report(false)
}

fn permissions(body: &str) -> String {
    format!(r#"{{"permissions":{{{body}}}}}"#)
}

#[test]
fn old_spellings_take_effect_with_one_warning_per_file() {
    crate::isolated::isolated!();
    let cases = [
        // (設定, 生效的模式, 警告中的舊寫法, 警告中的正式寫法)
        (r#""mode":"plan""#, PermissionMode::Plan, "permissions.mode", r#"permissions.defaultMode: "plan""#),
        (r#""mode":"BypassPermissions""#, PermissionMode::BypassPermissions, "permissions.mode", r#""bypassPermissions""#),
        (r#""defaultMode":"AcceptEdits""#, PermissionMode::AcceptEdits, r#""AcceptEdits""#, r#""acceptEdits""#),
        (r#""defaultMode":"accept""#, PermissionMode::AcceptEdits, r#""accept""#, r#""acceptEdits""#),
        (r#""defaultMode":"Manual""#, PermissionMode::Manual, r#""Manual""#, r#""manual""#),
        (r#""mode":"plan","defaultMode":"dontAsk""#, PermissionMode::DontAsk, "permissions.mode", r#""dontAsk""#),
    ];
    for (body, mode, old, current) in cases {
        for managed in [false, true] {
            let text = permissions(body);
            let r = if managed { load("{}", &text) } else { load(&text, "{}") };
            assert_eq!(r.settings.permissions.mode, mode, "{body}");
            assert!(!r.settings.permissions_fail_closed, "{body}");
            assert_eq!(r.warnings.len(), 1, "{body}：{:?}", r.warnings);
            let warning = &r.warnings[0];
            let file = if managed { "managed.json" } else { "settings.json" };
            for part in [old, current, file, "已棄用"] {
                assert!(warning.contains(part) && !warning.contains('\n'), "{body} 缺少 {part}：{warning}");
            }
        }
    }
}

/// 對照：正式寫法沒有警告。
#[test]
fn current_spellings_do_not_warn() {
    crate::isolated::isolated!();
    for value in ["default", "manual", "acceptEdits", "plan", "auto", "dontAsk", "bypassPermissions"] {
        let r = load(&permissions(&format!(r#""defaultMode":"{value}""#)), "{}");
        assert!(r.warnings.is_empty(), "{value}：{:?}", r.warnings);
    }
}

/// 無法對應的值不是舊寫法：回報錯誤並改用 `default`，不印棄用警告。
#[test]
fn unknown_values_are_not_reported_as_deprecated() {
    crate::isolated::isolated!();
    for body in [r#""defaultMode":"bogus""#, r#""mode":"bogus""#, r#""mode":5"#] {
        let r = load(&permissions(body), "{}");
        assert!(!r.settings.permissions_fail_closed && r.settings.permissions.mode == PermissionMode::Manual, "{body}");
        assert!(!r.warnings.is_empty() && r.warnings.iter().all(|w| !w.contains("已棄用")), "{body}：{:?}", r.warnings);
    }
}
