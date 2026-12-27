//! Unit tests for `ommd doctor` (REQ-065).

use super::checks::{auto_update_channel, auto_updates_status, search_status, truthy};
use super::*;
use serde_json::json;

#[test]
fn endpoint_socket_addr_parses_scheme_host_and_port() {
    assert_eq!(
        endpoint_socket_addr("http://127.0.0.1:4000"),
        Some("127.0.0.1:4000".parse().unwrap())
    );
    assert_eq!(
        endpoint_socket_addr("https://127.0.0.1:443/"),
        Some("127.0.0.1:443".parse().unwrap())
    );
    // No scheme: default to port 443.
    assert_eq!(
        endpoint_socket_addr("127.0.0.1:9000"),
        Some("127.0.0.1:9000".parse().unwrap())
    );
    assert!(endpoint_socket_addr("http://").is_none());
    assert!(endpoint_socket_addr("not:a:port").is_none());
}

#[test]
fn pick_commit_prefers_override_then_build_and_truncates() {
    let build = "0123456789abcdef0123456789abcdef01234567";
    assert_eq!(pick_commit(None, build), "0123456789ab");
    assert_eq!(pick_commit(Some("  ".into()), build), "0123456789ab");
    assert_eq!(pick_commit(Some("feedfacecafe1234".into()), build), "feedfacecafe");
    assert_eq!(pick_commit(None, ""), "unknown");
}

#[test]
fn build_commit_is_embedded() {
    // build.rs embeds the source commit; the test tree is a git checkout.
    assert!(BUILD_COMMIT.len() >= 12, "OMMD_BUILD_COMMIT not embedded: {BUILD_COMMIT:?}");
}

#[test]
fn auto_updates_follows_env_then_settings() {
    let none = |_: &str| None;
    assert_eq!(auto_updates_status(&none, &[]), "enabled");
    let traffic = |k: &str| (k == checks::TRAFFIC_ENV).then(|| "1".to_string());
    assert_eq!(
        auto_updates_status(&traffic, &[]),
        "disabled (set by env: CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC)"
    );
    let updater = |k: &str| (k == checks::AUTOUPDATER_ENV).then(|| "true".to_string());
    assert_eq!(auto_updates_status(&updater, &[]), "disabled (set by env: DISABLE_AUTOUPDATER)");
    let off = vec![(PathBuf::from("/s.json"), json!({"autoUpdates": false}))];
    assert_eq!(auto_updates_status(&none, &off), "disabled (set by config: autoUpdates in /s.json)");
    let senv = vec![(PathBuf::from("/s.json"), json!({"env": {"DISABLE_AUTOUPDATER": "1"}}))];
    assert!(auto_updates_status(&none, &senv).starts_with("disabled (set by settings env: DISABLE_AUTOUPDATER"));
    let on = vec![(PathBuf::from("/s.json"), json!({"autoUpdates": true}))];
    assert_eq!(auto_updates_status(&none, &on), "enabled");
    assert_eq!(auto_update_channel(&[]), "latest");
    assert_eq!(auto_update_channel(&[(PathBuf::new(), json!({"autoUpdatesChannel": "stable"}))]), "stable");
    assert!(truthy("ON") && !truthy("0") && !truthy(""));
}

#[tokio::test]
async fn search_status_reflects_probe_result() {
    let dir = tempfile::tempdir().unwrap();
    assert_eq!(search_status(dir.path()).await, "OK (bundled)");
    let missing = dir.path().join("does-not-exist");
    assert!(search_status(&missing).await.starts_with("failed (cannot create probe dir"));
}

#[test]
fn summary_line_counts_issues() {
    assert_eq!(summary_line(0), "No installation issues found.");
    assert_eq!(summary_line(1), "1 installation issue found.");
    assert_eq!(summary_line(3), "3 installation issues found.");
}

/// D-177 Redo：`ommd doctor` 會把 `report.warnings` 全部輸出（`- warning: …`），不中止，
/// rc 維持 0，警告不計入 issues（REQ-167 AC-167-07b）。不依賴 ~/* 環境檔案（CI 無
/// 這些檔），改用 `OMMD_SETTINGS_FILE` 指向一個會產生載入警告的臨時檔
///（`disableAllHooks` 非布林＋PreToolUse hook，由 `drop_invalid` 回報）。
#[tokio::test]
async fn doctor_emits_report_warnings() {
    let dir = tempfile::tempdir().unwrap();
    let settings_path = dir.path().join("settings.json");
    std::fs::write(
        &settings_path,
        r#"{"disableAllHooks": "yes", "hooks": {"PreToolUse": [{"hooks": [{"command": "x"}]}}]}
    "#,
    )
    .unwrap();
    unsafe { std::env::set_var("OMMD_SETTINGS_FILE", settings_path.to_str().unwrap()) };
    unsafe { std::env::set_var("CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC", "1") };
    let out = doctor_report().await;
    assert!(
        out.contains("- warning:"),
        "doctor 應輸出 report.warnings（- warning: …）：\n{out}"
    );
}

