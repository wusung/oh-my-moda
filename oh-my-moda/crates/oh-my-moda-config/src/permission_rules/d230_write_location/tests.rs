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
    assert_eq!(outcome, AddOutcome::Added { ignore_warning: None });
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
    assert_eq!(outcome, AddOutcome::Added { ignore_warning: None });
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

/// 自訂目標（非 `.claude/settings.local.json`）不屬於本機層，`add_rule_to_file` 寫入成功且不觸發本機層 `after_create`（忽略清單不變）。
#[test]
fn add_rule_custom_target_not_local_layer() {
    let dir = tempfile::tempdir().unwrap();
    let custom = dir.path().join("custom.json");
    let outcome = add_rule_to_file(&custom, RuleList::Allow, "Read(*)").unwrap();
    assert_eq!(outcome, AddOutcome::Added { ignore_warning: None });
    assert!(
        std::fs::read_to_string(&custom).unwrap().contains("Read(*)"),
        "自訂檔應含規則"
    );
}

/// 本機層 `.claude/settings.local.json` 新檔寫入成功（`after_create` 會在本機層被嘗試呼叫）。
#[test]
fn add_rule_local_layer_new_file_writes_successfully() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(dir.path().join(".claude")).unwrap();
    let local = dir.path().join(".claude/settings.local.json");
    let outcome = add_rule_to_file(&local, RuleList::Allow, "Read(*)").unwrap();
    assert_eq!(outcome, AddOutcome::Added { ignore_warning: None });
    assert!(
        std::fs::read_to_string(&local).unwrap().contains("Read(*)"),
        "本機層檔應含規則"
    );
}

/// 規則只在 omod.json 佔位檔中，從本機層 remove 時不碰 omod.json，且回傳 Ok(false)。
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
