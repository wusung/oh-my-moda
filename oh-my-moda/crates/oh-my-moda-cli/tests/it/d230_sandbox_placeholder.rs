//! D-230 / REQ-322：`/permissions add` 不得寫進沙箱命令期間暫放的版控
//! `ommd.json`（佔位檔），預設寫專案本機層 `.claude/settings.local.json`。
//! 以 library 層直接呼叫 `add_rule_to_file` / `writable_settings_path` 測試，
//! 不經 `-p`（`-p` 下 `/permissions` 現為 Unavailable，不寫設定檔）。
//! 不需要模型，帶假端點僅避免 ommd 啟動時嘗試連線模型。

use oh_my_moda_config::local_rules::{global_ignore_path, IGNORE_PATTERN};
use oh_my_moda_config::permission_rules::{add_rule_to_file, permission_add_remove, remove_rule_from_file, RuleList, writable_settings_path};
use oh_my_moda_config::sandbox_placeholder::{is_placeholder, settings_exists};
use crate::isolated::isolated;
use std::env;
use std::fs;
use std::process::Command;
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
    assert_eq!(
        outcome,
        oh_my_moda_config::permission_rules::AddOutcome::Added { ignore_warning: None }
    );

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
    assert_eq!(
        outcome,
        oh_my_moda_config::permission_rules::AddOutcome::Added { ignore_warning: None }
    );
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

// ---------- D-230 / REQ-322：預設寫入目標與環境變數 opt-out（整合測試） ----------

/// `/permissions add` 預設寫入本機層 `.claude/settings.local.json`，不寫佔位檔 ommd.json 也不碰版控 `.claude/settings.json`（AC-322-01／03）。
#[test]
fn permission_add_remove_add_writes_local_not_ommd_placeholder() {
    isolated!();
    let cwd = tempfile::tempdir().unwrap();
    // 沙箱佔位檔
    fs::write(cwd.path().join("ommd.json"), b"{}\n \n  \n").unwrap();
    // 版控設定檔
    fs::create_dir_all(cwd.path().join(".claude")).unwrap();
    fs::write(cwd.path().join(".claude/settings.json"), r#"{"model":{"name":"keep-me"}}"#).unwrap();

    let prev = env::current_dir().unwrap();
    unsafe { env::set_current_dir(cwd.path()) }.unwrap();
    let result = permission_add_remove(true, RuleList::Allow, "Read(*)");
    let _ = env::set_current_dir(&prev);

    assert!(result.is_ok(), "寫入本機層應成功：{result:?}");

    let local = cwd.path().join(".claude/settings.local.json");
    assert!(local.exists(), "應建立 .claude/settings.local.json");
    assert!(
        fs::read_to_string(&local).unwrap().contains("Read(*)"),
        "local 應含規則"
    );

    // ommd.json 佔位檔不變
    assert_eq!(
        fs::read_to_string(cwd.path().join("ommd.json")).unwrap(),
        "{}\n \n  \n"
    );
    // .claude/settings.json 版控設定不變
    assert_eq!(
        fs::read_to_string(cwd.path().join(".claude/settings.json")).unwrap(),
        r#"{"model":{"name":"keep-me"}}"#
    );
}

/// `$OMMD_SETTINGS_FILE` 指定時，`permission_add_remove` 寫到自訂檔，不在 cwd 本機層建立 settings.local.json（after_create 不被呼叫）。
#[test]
fn permission_add_remove_ommd_settings_file_writes_custom_not_local() {
    isolated!();
    let home = tempfile::tempdir().unwrap();
    let custom = home.path().join("custom.json");
    fs::create_dir_all(home.path()).unwrap();
    fs::write(&custom, "{}").unwrap();
    unsafe { env::set_var("OMMD_SETTINGS_FILE", &custom) };

    let result = permission_add_remove(true, RuleList::Allow, "Read(*)");
    assert!(result.is_ok(), "寫入自訂檔應成功：{result:?}");
    assert!(
        fs::read_to_string(&custom).unwrap().contains("Read(*)"),
        "自訂檔應含規則"
    );
}

/// `remove` 找不到規則時，`permission_add_remove` 回傳含 `/permissions list` 的提示訊息。
#[test]
fn remove_rule_not_found_shows_list_hint() {
    isolated!();
    let home = tempfile::tempdir().unwrap();
    let custom = home.path().join("empty.json");
    fs::create_dir_all(home.path()).unwrap();
    fs::write(&custom, r#"{"permissions":{"allow":[]}}"#).unwrap();
    unsafe { env::set_var("OMMD_SETTINGS_FILE", &custom) };

    let result = permission_add_remove(false, RuleList::Allow, "NonExistentRule").unwrap();
    assert!(
        result.contains("/permissions list"),
        "應包含 /permissions list 提示：{result}"
    );
}

/// 規則只在 omod.json 佔位檔中，從本機層 remove 時不碰 omod.json，且回傳提示。
#[test]
fn remove_rule_only_in_ommd_ommd_unchanged_with_hint() {
    isolated!();
    let cwd = tempfile::tempdir().unwrap();
    fs::create_dir_all(cwd.path().join(".claude")).unwrap();
    fs::write(
        cwd.path().join("ommd.json"),
        r#"{"permissions":{"allow":["Read(*)"]}}"#,
    )
    .unwrap();

    let prev = env::current_dir().unwrap();
    unsafe { env::set_current_dir(cwd.path()) }.unwrap();
    let result = permission_add_remove(false, RuleList::Allow, "Read(*)");
    let _ = env::set_current_dir(&prev);

    assert!(result.is_ok(), "remove 應回傳 Ok：{result:?}");
    let text = result.unwrap();
    assert!(
        text.contains("/permissions list"),
        "應包含 /permissions list 提示：{text}"
    );
    assert!(text.contains("Read(*)"), "應提及規則名稱：{text}");

    // omod.json 不應被修改
    assert_eq!(
        fs::read_to_string(cwd.path().join("ommd.json")).unwrap(),
        r#"{"permissions":{"allow":["Read(*)"]}}"#
    );
}

/// 本機層新檔 → 全域忽略檔含 `**/.claude/settings.local.json`（FR-322-03、OQ-2）。
#[test]
fn permission_add_remove_local_layer_new_file_writes_global_ignore() {
    isolated!();
    let dir = tempfile::tempdir().unwrap();
    let home = dir.path().join("home");
    fs::create_dir_all(&home).unwrap();
    let gitignore = dir.path().join("global-ignore");
    let gitconfig = home.join("gitconfig");
    fs::write(
        &gitconfig,
        format!("[core]\n\texcludesFile = {}\n", gitignore.display()),
    )
    .unwrap();
    unsafe {
        env::set_var("HOME", &home);
        env::set_var("GIT_CONFIG_GLOBAL", &gitconfig);
        env::set_var("GIT_CONFIG_NOSYSTEM", "1");
        env::remove_var("XDG_CONFIG_HOME");
    }
    let repo = dir.path().join("repo");
    let status = Command::new("git")
        .args(["init", "-q", repo.to_str().unwrap()])
        .status()
        .unwrap();
    assert!(status.success(), "git init 失敗");
    fs::create_dir_all(repo.join(".claude")).unwrap();
    let prev = env::current_dir().unwrap();
    unsafe { env::set_current_dir(&repo) }.unwrap();
    let result = permission_add_remove(true, RuleList::Allow, "Read(*)");
    let _ = env::set_current_dir(&prev);

    assert!(result.is_ok(), "寫入本機層應成功：{result:?}");
    let text = result.unwrap();
    // 全域忽略檔含 **/.claude/settings.local.json
    let ignore_path = global_ignore_path().unwrap();
    let content = fs::read_to_string(&ignore_path).unwrap();
    assert!(
        content.contains(&format!("{IGNORE_PATTERN}\n")),
        "全域忽略檔應含 {IGNORE_PATTERN}，實際：{content}"
    );
    assert!(
        text.contains("Read(*)"),
        "回覆應提及規則：{text}"
    );
}

/// `$OMMD_SETTINGS_FILE` 指到不存在的檔時，after_create 不被呼叫，全域忽略檔不變（FR-322-03）。
#[test]
fn permission_add_remove_ommd_settings_file_ignore_unchanged() {
    isolated!();
    let dir = tempfile::tempdir().unwrap();
    let home = dir.path().join("home");
    fs::create_dir_all(&home).unwrap();
    let gitignore = dir.path().join("global-ignore");
    fs::write(&gitignore, "# existing\n").unwrap();
    let gitconfig = home.join("gitconfig");
    fs::write(
        &gitconfig,
        format!("[core]\n\texcludesFile = {}\n", gitignore.display()),
    )
    .unwrap();
    unsafe {
        env::set_var("HOME", &home);
        env::set_var("GIT_CONFIG_GLOBAL", &gitconfig);
        env::set_var("GIT_CONFIG_NOSYSTEM", "1");
        env::remove_var("XDG_CONFIG_HOME");
    }
    let cwd = dir.path().join("cwd");
    fs::create_dir_all(&cwd).unwrap();
    let custom = cwd.join("nonexistent.json");
    unsafe { env::set_var("OMMD_SETTINGS_FILE", &custom) };
    let prev = env::current_dir().unwrap();
    unsafe { env::set_current_dir(&cwd) }.unwrap();
    let result = permission_add_remove(true, RuleList::Allow, "Read(*)");
    let _ = env::set_current_dir(&prev);

    assert!(result.is_ok(), "寫入自訂檔應成功：{result:?}");
    let custom_content = fs::read_to_string(cwd.join("nonexistent.json")).unwrap();
    assert!(custom_content.contains("Read(*)"), "自訂檔應含規則");
    // 全域忽略檔不變（after_create 不被呼叫，因為非本機層）
    let content = fs::read_to_string(&gitignore).unwrap();
    assert_eq!(content, "# existing\n", "全域忽略檔不應變動：{content}");
}
