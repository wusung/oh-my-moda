//! SA-401（REQ-338）：顯示、複製、通知偏好設定鍵的讀取與驗證。
//! 本輪僅做 FR-338-01、04、05、06，不新增任何功能；全部 17 個鍵列於不適用清單。
//! 驗收：AC-338-01、02、05、06。
//! 以 `Settings::load_with_report`（生產載入路徑，含 `from_file` 鍵級降級）驗證，不啟動 ommd 二進位檔，不連網。

use std::env;
use std::fs;
use std::path::PathBuf;
use std::sync::Mutex;

use oh_my_moda_config::settings::{display_interaction::NOT_APPLICABLE, Settings};
use oh_my_moda_config::SettingsReport;

static ENV_LOCK: Mutex<()> = Mutex::new(());

/// 全部 17 個鍵、型別正確（與 REQ-338 附表一致）。
fn all_keys_correct() -> String {
    r#"{
        "autoScrollEnabled": false,
        "wheelScrollAccelerationEnabled": false,
        "syntaxHighlightingDisabled": true,
        "maxProseWidth": 60,
        "emojiCompletionEnabled": false,
        "terminalProgressBarEnabled": false,
        "terminalTitleFromRename": false,
        "footerLinksRegexes": ["todo-#"],
        "prStatusFooterEnabled": false,
        "awaySummaryEnabled": false,
        "copyOnSelect": false,
        "copyFullResponse": true,
        "diffTool": "vscode",
        "externalEditorContext": true,
        "spellcheck": {"enabled": true},
        "showNotificationPreviews": false,
        "inputNeededNotifEnabled": true
    }"#
    .to_string()
}

/// 全部 17 個鍵、非預設值（AC-338-05 用，與未設定時應等價）。
fn all_keys_non_default() -> String {
    r#"{
        "autoScrollEnabled": true,
        "wheelScrollAccelerationEnabled": true,
        "syntaxHighlightingDisabled": false,
        "maxProseWidth": 120,
        "emojiCompletionEnabled": true,
        "terminalProgressBarEnabled": true,
        "terminalTitleFromRename": true,
        "footerLinksRegexes": ["fixme"],
        "prStatusFooterEnabled": true,
        "awaySummaryEnabled": true,
        "copyOnSelect": true,
        "copyFullResponse": false,
        "diffTool": "auto",
        "externalEditorContext": false,
        "spellcheck": {"enabled": false, "checker": "hunspell"},
        "showNotificationPreviews": true,
        "inputNeededNotifEnabled": false
    }"#
    .to_string()
}

/// `autoScrollEnabled` 型別錯誤 + 權限規則對照（AC-338-02）。
fn auto_scroll_type_error() -> String {
    r#"{
        "autoScrollEnabled": "nope",
        "permissions": {"deny": ["Bash(rm *)"]}
    }"#
    .to_string()
}

/// 隔離環境載入 settings：暫存 HOME／OMMD_SETTINGS_FILE，移除 managed 與模型相關環境變數，
/// 避免外部環境干擾；呼叫端負責 `remove_dir_all(base)`。
fn load_isolated(content: &str) -> (SettingsReport, PathBuf) {
    let _guard = ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let base = std::env::temp_dir().join(format!(
        "ommd-sa401-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fs::create_dir_all(base.join("home")).unwrap();
    let file = base.join("settings.json");
    fs::write(&file, content).unwrap();
    let saved: Vec<(&str, Option<String>)> = [
        "HOME", "OMMD_SETTINGS_FILE", "OMMD_MANAGED_SETTINGS_FILE", "OMD_SETTINGS_FILE",
        "OMD_MANAGED_SETTINGS_FILE", "OMMD_MODEL", "OMMD_DEFAULT_OPUS_MODEL",
        "OMMD_DEFAULT_SONNET_MODEL", "OMMD_DEFAULT_HAIKU_MODEL", "ANTHROPIC_MODEL",
        "ANTHROPIC_DEFAULT_OPUS_MODEL", "ANTHROPIC_DEFAULT_SONNET_MODEL",
        "ANTHROPIC_DEFAULT_HAIKU_MODEL",
    ]
    .iter()
    .map(|k| (*k, env::var(k).ok()))
    .collect();
    unsafe {
        env::set_var("HOME", base.join("home"));
        env::set_var("OMMD_SETTINGS_FILE", &file);
        env::remove_var("OMMD_MANAGED_SETTINGS_FILE");
        env::remove_var("OMD_SETTINGS_FILE");
        env::remove_var("OMD_MANAGED_SETTINGS_FILE");
        env::remove_var("OMMD_MODEL");
        env::remove_var("OMMD_DEFAULT_OPUS_MODEL");
        env::remove_var("OMMD_DEFAULT_SONNET_MODEL");
        env::remove_var("OMMD_DEFAULT_HAIKU_MODEL");
        env::remove_var("ANTHROPIC_MODEL");
        env::remove_var("ANTHROPIC_DEFAULT_OPUS_MODEL");
        env::remove_var("ANTHROPIC_DEFAULT_SONNET_MODEL");
        env::remove_var("ANTHROPIC_DEFAULT_HAIKU_MODEL");
    }
    let report = Settings::load_with_report(false);
    unsafe {
        for (k, v) in &saved {
            match v {
                Some(v) => env::set_var(k, v),
                None => env::remove_var(k),
            }
        }
    }
    (report, base)
}

fn cleanup(base: PathBuf) {
    let _ = fs::remove_dir_all(&base);
}

/// AC-338-01（FR-338-01）：全部鍵型別正確 → 載入成功，無「did not load」訊息，不 fail-closed。
#[test]
fn ac338_01_all_keys_type_correct_loads() {
    let (report, base) = load_isolated(&all_keys_correct());
    assert!(!report.settings.permissions_fail_closed, "型別正確不得 fail-closed：{:?}", report.warnings);
    assert!(
        !report.warnings.iter().any(|w| w.contains("did not load")),
        "不得出現 did not load：{:?}",
        report.warnings
    );
    // 鍵皆被接受（型別正確，退回對應 Some 值）。
    assert_eq!(report.settings.auto_scroll_enabled, Some(false));
    assert_eq!(report.settings.max_prose_width, Some(60));
    assert_eq!(report.settings.diff_tool, Some("vscode".to_string()));
    cleanup(base);
}

/// AC-338-01 對照：型別正確時每個鍵皆可解析為預期型別。
#[test]
fn ac338_01_each_key_parses_to_expected_type() {
    let (report, base) = load_isolated(&all_keys_correct());
    assert_eq!(report.settings.wheel_scroll_acceleration_enabled, Some(false));
    assert_eq!(report.settings.syntax_highlighting_disabled, Some(true));
    assert_eq!(report.settings.emoji_completion_enabled, Some(false));
    assert_eq!(report.settings.terminal_progress_bar_enabled, Some(false));
    assert_eq!(report.settings.terminal_title_from_rename, Some(false));
    assert_eq!(report.settings.footer_links_regexes, Some(vec!["todo-#".to_string()]));
    assert_eq!(report.settings.pr_status_footer_enabled, Some(false));
    assert_eq!(report.settings.away_summary_enabled, Some(false));
    assert_eq!(report.settings.copy_on_select, Some(false));
    assert_eq!(report.settings.copy_full_response, Some(true));
    assert_eq!(report.settings.external_editor_context, Some(true));
    assert_eq!(report.settings.spellcheck, Some(serde_json::json!({"enabled": true})));
    assert_eq!(report.settings.show_notification_previews, Some(false));
    assert_eq!(report.settings.input_needed_notif_enabled, Some(true));
    cleanup(base);
}

/// AC-338-02（FR-338-01）：`autoScrollEnabled: "nope"` 型別錯誤 → 依 REQ-011 鍵級降級，
/// 整個 settings 檔仍生效（以權限規則 deny 為對照證據），不 fail-closed。
#[test]
fn ac338_02_type_error_settings_still_effective() {
    let (report, base) = load_isolated(&auto_scroll_type_error());
    assert!(!report.settings.permissions_fail_closed, "型別錯誤不得 fail-closed：{:?}", report.warnings);
    assert!(report.settings.fail_closed_source.is_none(), "不得記錄 fail-closed 來源：{:?}", report.settings.fail_closed_source);
    // 權限規則仍生效（證據：設定檔整體未靜默失效）。
    assert_eq!(report.settings.permissions.deny, vec!["Bash(rm *)".to_string()]);
    // 型別錯誤的鍵退回預設（None），其餘權限與設定不受影響。
    assert_eq!(report.settings.auto_scroll_enabled, None);
    cleanup(base);
}

/// AC-338-02 對照：同一鍵型別正確時正常接受，權限規則同樣生效。
#[test]
fn ac338_02_type_correct_counterpart() {
    let (report, base) = load_isolated(
        r#"{"autoScrollEnabled": true, "permissions": {"deny": ["Bash(rm *)"]}}"#,
    );
    assert!(!report.settings.permissions_fail_closed);
    assert_eq!(report.settings.auto_scroll_enabled, Some(true));
    assert_eq!(report.settings.permissions.deny, vec!["Bash(rm *)".to_string()]);
    cleanup(base);
}

/// AC-338-05（FR-338-05）：未實作的鍵全部設為非預設值，載入成功且與未設定時等價
///（不 fail-closed、不影響其他設定）。
#[test]
fn ac338_05_unimplemented_keys_non_default() {
    let (report, base) = load_isolated(&all_keys_non_default());
    assert!(!report.settings.permissions_fail_closed, "未實作鍵不得 fail-closed：{:?}", report.warnings);
    assert!(report.settings.fail_closed_source.is_none());
    // 與未設定時等價：不 fail-closed、permissions 仍可獨立載入。
    let (empty, base2) = load_isolated(r#"{"permissions": {"allow": ["Bash(cargo *)"]}}"#);
    assert_eq!(report.settings.permissions_fail_closed, empty.settings.permissions_fail_closed);
    cleanup(base2);
    cleanup(base);
}

/// AC-338-06（FR-338-06）：`/config` 不得顯示未實作的鍵。ommd 未實作 `/config` 與這些鍵的
/// 對應功能，故全部 17 鍵列於不適用清單，不得出現在設定輸出；此處驗證清單完整且載入不錯誤。
#[test]
fn ac338_06_config_excludes_unimplemented_keys() {
    // REQ-338 附表共 17 個鍵。
    assert_eq!(NOT_APPLICABLE.len(), 17, "不適用清單應包含全部 17 個鍵，實際 {}：{:?}", NOT_APPLICABLE.len(), NOT_APPLICABLE);
    let expected = [
        "autoScrollEnabled", "awaySummaryEnabled", "copyFullResponse", "copyOnSelect", "diffTool",
        "emojiCompletionEnabled", "externalEditorContext", "footerLinksRegexes",
        "inputNeededNotifEnabled", "maxProseWidth", "prStatusFooterEnabled",
        "showNotificationPreviews", "spellcheck", "syntaxHighlightingDisabled",
        "terminalProgressBarEnabled", "terminalTitleFromRename", "wheelScrollAccelerationEnabled",
    ];
    let actual: Vec<&str> = NOT_APPLICABLE.iter().map(|(k, _)| *k).collect();
    for key in &expected {
        assert!(actual.contains(key), "不適用清單缺少 {key}：{actual:?}");
    }
    // 載入全部鍵不報錯（未實作鍵不得導致設定檔失效）。
    let (report, base) = load_isolated(&all_keys_correct());
    assert!(!report.settings.permissions_fail_closed);
    cleanup(base);
}
