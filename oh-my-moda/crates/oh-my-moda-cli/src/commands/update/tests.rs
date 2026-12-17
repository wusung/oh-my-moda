//! Unit tests for `ommd update` (REQ-072).

use super::*;

#[test]
fn version_lt_compares_semver() {
    assert!(version_lt("1.0.0", "1.0.1"));
    assert!(version_lt("1.0.0", "1.1.0"));
    assert!(version_lt("1.0.0", "2.0.0"));
    assert!(version_lt("1.0", "1.0.1"));
    assert!(version_lt("1.0.0", "1.0.10"));
    // 相等或較大不視為小於。
    assert!(!version_lt("1.0.0", "1.0.0"));
    assert!(!version_lt("1.0.1", "1.0.0"));
    assert!(!version_lt("2.0.0", "1.0.0"));
    assert!(!version_lt("1.0.10", "1.0.2"));
}

#[test]
fn verify_sha256_matches_and_mismatch() {
    let content = b"hello world";
    let expected = format!("{:x}", sha2::Sha256::digest(content));
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("file.bin");
    fs::write(&path, content).unwrap();

    assert!(verify_sha256(&path, &expected).is_ok());
    assert!(verify_sha256(
        &path,
        "0000000000000000000000000000000000000000000000000000000000000000"
    )
    .is_err());
}

#[test]
fn detect_install_method_respects_package_manager_env() {
    unsafe {
        std::env::set_var("OMMD_UPDATE_PACKAGE_MANAGER", "homebrew");
    }
    let result = detect_install_method();
    let hint = match &result {
        InstallMethod::PackageManager { hint } => hint.clone(),
        _ => panic!("expected PackageManager, got {:?}", result),
    };
    assert!(hint.contains("homebrew"));
    unsafe {
        std::env::remove_var("OMMD_UPDATE_PACKAGE_MANAGER");
    }
}

#[test]
fn atomic_replace_with_backup_creates_prev() {
    let dir = tempfile::tempdir().unwrap();
    let exe = dir.path().join("ommd");
    fs::write(&exe, b"old-version-binary").unwrap();

    let temp = dir.path().join(".ommd-update-1.tmp");
    fs::write(&temp, b"new-version-binary").unwrap();

    let prev = dir.path().join("ommd.prev");
    atomic_replace_with_backup(&exe, &temp, &prev).unwrap();

    // 現行檔已換成新版本。
    assert_eq!(fs::read(&exe).unwrap(), b"new-version-binary");
    // .prev 備份保留舊版本。
    assert_eq!(fs::read(&prev).unwrap(), b"old-version-binary");
    // 暫存檔已被消耗。
    assert!(!temp.exists());
}

#[test]
fn atomic_replace_failure_leaves_original_intact() {
    let dir = tempfile::tempdir().unwrap();
    let exe = dir.path().join("ommd");
    fs::write(&exe, b"original").unwrap();

    // temp 路徑位於不同（不存在）目錄，rename 會失敗。
    let temp = dir.path().join("nonexistent").join("temp.bin");
    let prev = dir.path().join("ommd.prev");

    let err = atomic_replace_with_backup(&exe, &temp, &prev).unwrap_err();
    assert!(matches!(err, UpdateError::Io(_)));

    // 原始檔未被修改。
    assert_eq!(fs::read(&exe).unwrap(), b"original");
    assert!(!dir.path().join("ommd.prev").exists());
}
