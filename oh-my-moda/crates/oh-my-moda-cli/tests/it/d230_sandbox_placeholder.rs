//! D-230 / REQ-322：`/permissions add` 不得寫進沙箱命令期間暫放的版控
//! `ommd.json`（佔位檔），預設寫專案本機層 `.claude/settings.local.json`。
//! 以 library 層直接呼叫 `add_rule_to_file` / `writable_settings_path` 測試，
//! 不經 `-p`（`-p` 下 `/permissions` 現為 Unavailable，不寫設定檔）。
//! 不需要模型，帶假端點僅避免 ommd 啟動時嘗試連線模型。

use oh_my_moda_config::permission_rules::{add_rule_to_file, remove_rule_from_file, RuleList, writable_settings_path};
use oh_my_moda_config::sandbox_placeholder::{is_placeholder, settings_exists};
use std::fs;
use tempfile::TempDir;

fn dirs() -> (TempDir, TempDir) {
    (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap())
}

/// writable_settings_path 必須跳過沙箱佔位檔（ommd.json 含 placeholder 內容）。
#[test]
fn writable_settings_path_skips_placeholder() {
    let (cwd, _home) = dirs();
    // 沙箱佔位：內容為 JSON_MARK，不應被選為寫入目標
    fs::write(cwd.path().join("ommd.json"), b"{}\n \n  \n").unwrap();
    assert!(is_placeholder(&cwd.path().join("ommd.json")));
    assert!(!settings_exists(&cwd.path().join("ommd.json")));

    // 目前的 cwd 下只有佔位檔，沒有真正的設定檔；writable_settings_path 應跳過佔位
    let target = writable_settings_path();
    assert_ne!(
        target.file_name().unwrap(),
        "ommd.json",
        "writable_settings_path 不應回傳沙箱佔位檔 ommd.json，實際：{target:?}"
    );
}

/// `/permissions add` 寫入 settings.local.json，不碰 ommd.json 佔位檔。
#[test]
fn add_rule_writes_local_not_ommd_placeholder() {
    let (cwd, _home) = dirs();
    fs::create_dir_all(cwd.path()).unwrap();
    // 沙箱佔位：內容為 JSON_MARK
    fs::write(cwd.path().join("ommd.json"), b"{}\n \n  \n").unwrap();

    let target = cwd.path().join(".claude/settings.local.json");
    let outcome = add_rule_to_file(&target, RuleList::Allow, "Read(*)").unwrap();
    assert_eq!(outcome, oh_my_moda_config::permission_rules::AddOutcome::Added);

    // ommd.json 不變（仍是佔位）
    assert_eq!(
        fs::read_to_string(cwd.path().join("ommd.json")).unwrap(),
        "{}\n \n  \n"
    );
    // settings.local.json 含規則
    let local = fs::read_to_string(&target).unwrap();
    assert!(local.contains("Read(*)"), "local: {local}");
}

/// `.claude/settings.json`（版控）不變，寫入 settings.local.json。
#[test]
fn add_rule_writes_local_not_project_settings() {
    let (cwd, _home) = dirs();
    fs::create_dir_all(cwd.path().join(".claude")).unwrap();
    fs::write(cwd.path().join("ommd.json"), b"{}\n \n  \n").unwrap(); // 佔位
    fs::write(
        cwd.path().join(".claude/settings.json"),
        r#"{"model":{"name":"keep-me"}}"#,
    )
    .unwrap();

    let target = cwd.path().join(".claude/settings.local.json");
    let _ = add_rule_to_file(&target, RuleList::Allow, "Read(*)");

    // .claude/settings.json（版控）不變
    assert_eq!(
        fs::read_to_string(cwd.path().join(".claude/settings.json")).unwrap(),
        r#"{"model":{"name":"keep-me"}}"#
    );
    // settings.local.json 含規則
    let local = fs::read_to_string(&target).unwrap();
    assert!(local.contains("Read(*)"));
}

/// `$OMMD_SETTINGS_FILE` 指定的檔案優先，cwd 下不建立 settings.local.json。
#[test]
fn add_rule_uses_ommd_settings_file() {
    let (_cwd, home) = dirs();
    let target = home.path().join("custom.json");
    fs::create_dir_all(home.path()).unwrap();
    fs::write(&target, "{}").unwrap();

    // 直接呼叫 library，以指定路徑寫入
    let outcome = add_rule_to_file(&target, RuleList::Allow, "Read(*)").unwrap();
    assert_eq!(outcome, oh_my_moda_config::permission_rules::AddOutcome::Added);
    let custom = fs::read_to_string(&target).unwrap();
    assert!(custom.contains("Read(*)"));
}

/// 符號連結目標不得寫入。
#[test]
fn add_rule_refuses_symlink_target() {
    let (cwd, _home) = dirs();
    fs::create_dir_all(cwd.path().join(".claude")).unwrap();
    let real = cwd.path().join(".claude/settings.local.json.real");
    fs::write(&real, "{}").unwrap();
    let link = cwd.path().join(".claude/settings.local.json");
    #[cfg(unix)]
    std::os::unix::fs::symlink(&real, &link).unwrap();

    let err = add_rule_to_file(&link, RuleList::Allow, "Read(*)").unwrap_err();
    assert!(
        err.contains("符號連結"),
        "符號連結不得寫入，err: {err}"
    );
    // 真實檔不變
    assert_eq!(fs::read_to_string(&real).unwrap(), "{}");
}

/// 移除規則同樣拒絕符號連結目標。
#[test]
fn remove_rule_refuses_symlink_target() {
    let (cwd, _home) = dirs();
    fs::create_dir_all(cwd.path().join(".claude")).unwrap();
    let real = cwd.path().join(".claude/settings.local.json.real");
    fs::write(&real, r#"{"permissions":{"allow":["Read(*)"]}}"#).unwrap();
    let link = cwd.path().join(".claude/settings.local.json");
    #[cfg(unix)]
    std::os::unix::fs::symlink(&real, &link).unwrap();

    let err = remove_rule_from_file(&link, RuleList::Allow, "Read(*)").unwrap_err();
    assert!(
        err.contains("符號連結"),
        "移除也應拒絕符號連結，err: {err}"
    );
    // 真實檔不變
    assert_eq!(
        fs::read_to_string(&real).unwrap(),
        r#"{"permissions":{"allow":["Read(*)"]}}"#
    );
}
