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
