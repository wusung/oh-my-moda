use super::*;
#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;

// ---------- D-230 / REQ-322：寫入目標與保護 ----------

#[test]
fn add_rule_refuses_symlink_target() {
    let dir = tempfile::tempdir().unwrap();
    let real = dir.path().join("real.json");
    std::fs::write(&real, "{}").unwrap();
    let link = dir.path().join("link.json");
    std::os::unix::fs::symlink(&real, &link).unwrap();
    let err = add_rule_to_file(&link, RuleList::Allow, "Read(*)").unwrap_err();
    assert!(err.contains("符號連結"), "{err}");
    // 連結未被寫入，真實檔也不變
    assert_eq!(std::fs::read_to_string(&real).unwrap(), "{}");
}

#[cfg(unix)]
#[test]
fn add_rule_creates_new_file_with_0600() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("settings.local.json");
    let outcome = add_rule_to_file(&path, RuleList::Allow, "Read(*)").unwrap();
    assert_eq!(outcome, AddOutcome::Added);
    let meta = path.metadata().unwrap();
    assert_eq!(
        meta.permissions().mode() & 0o777,
        0o600,
        "新建設定檔必須是 0600"
    );
    let content: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
    assert_eq!(
        content["permissions"]["allow"],
        serde_json::json!(["Read(*)"])
    );
}

#[cfg(unix)]
#[test]
fn add_rule_preserves_existing_file_permissions() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("settings.local.json");
    std::fs::write(&path, r#"{"permissions":{"allow":[]}}"#).unwrap();
    std::fs::set_permissions(
        &path,
        std::fs::Permissions::from_mode(0o644),
    )
    .unwrap();
    let outcome = add_rule_to_file(&path, RuleList::Allow, "Read(*)").unwrap();
    assert_eq!(outcome, AddOutcome::Added);
    let meta = path.metadata().unwrap();
    assert_eq!(
        meta.permissions().mode() & 0o777,
        0o644,
        "既有檔案權限不得被改變"
    );
}

#[cfg(unix)]
#[test]
fn remove_rule_refuses_symlink_target() {
    let dir = tempfile::tempdir().unwrap();
    let real = dir.path().join("real.json");
    std::fs::write(&real, r#"{"permissions":{"allow":["Read(*)"]}}"#).unwrap();
    let link = dir.path().join("link.json");
    std::os::unix::fs::symlink(&real, &link).unwrap();
    let err = remove_rule_from_file(&link, RuleList::Allow, "Read(*)").unwrap_err();
    assert!(err.contains("符號連結"), "{err}");
    assert_eq!(
        std::fs::read_to_string(&real).unwrap(),
        r#"{"permissions":{"allow":["Read(*)"]}}"#
    );
}

// ---------- D-230 / REQ-322：after_create 僅在本機層呼叫；remove 找不到規則的提示 ----------

/// `$OMMD_SETTINGS_FILE` 指定時，`permission_add_remove` 寫到該檔，不在 cwd 本機層建立 settings.local.json（after_create 不被呼叫）。
#[test]
fn permission_add_remove_ommd_settings_file_writes_custom_not_local() {
    let home = tempfile::tempdir().unwrap();
    let custom = home.path().join("custom.json");
    std::fs::create_dir_all(home.path()).unwrap();
    std::fs::write(&custom, "{}").unwrap();
    unsafe { std::env::set_var("OMMD_SETTINGS_FILE", &custom) };

    let result = permission_add_remove(true, RuleList::Allow, "Read(*)");
    assert!(result.is_ok(), "寫入自訂檔應成功：{result:?}");
    assert!(
        std::fs::read_to_string(&custom).unwrap().contains("Read(*)"),
        "自訂檔應含規則"
    );
}

/// `remove` 找不到規則時，`permission_add_remove` 回傳含 `/permissions list` 的提示訊息。
#[test]
fn remove_rule_not_found_shows_list_hint() {
    let home = tempfile::tempdir().unwrap();
    let custom = home.path().join("empty.json");
    std::fs::create_dir_all(home.path()).unwrap();
    std::fs::write(&custom, r#"{"permissions":{"allow":[]}}"#).unwrap();
    unsafe { std::env::set_var("OMMD_SETTINGS_FILE", &custom) };

    let result = permission_add_remove(false, RuleList::Allow, "NonExistentRule").unwrap();
    assert!(
        result.contains("/permissions list"),
        "應包含 /permissions list 提示：{result}"
    );
}

/// 規則只在 omod.json 佔位檔中，從本機層移除時不應碰 omod.json，且回傳提示。
#[test]
fn remove_rule_only_in_ommd_ommd_unchanged() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(dir.path().join(".claude")).unwrap();
    std::fs::write(
        dir.path().join("ommd.json"),
        r#"{"permissions":{"allow":["Read(*)"]}}"#,
    )
    .unwrap();

    let target = dir.path().join(".claude/settings.local.json");
    let result = remove_rule_from_file(&target, RuleList::Allow, "Read(*)");
    assert_eq!(result, Ok(false), "規則不在目標檔中應回傳 Ok(false)");

    // omod.json 不應被修改
    assert_eq!(
        std::fs::read_to_string(dir.path().join("ommd.json")).unwrap(),
        r#"{"permissions":{"allow":["Read(*)"]}}"#
    );
}
