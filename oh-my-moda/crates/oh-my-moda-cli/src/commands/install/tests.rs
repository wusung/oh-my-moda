//! Unit tests for `ommd install` (REQ-102).

use super::*;

#[test]
fn parse_target_stable_latest_and_version() {
    assert!(matches!(parse_target("stable").unwrap(), InstallTarget::Stable));
    assert!(matches!(parse_target("latest").unwrap(), InstallTarget::Latest));
    match parse_target("1.2.3").unwrap() {
        InstallTarget::Version(v) => assert_eq!(v, "1.2.3"),
        other => panic!("expected Version(1.2.3), got {other:?}"),
    }
    match parse_target("2.0.0").unwrap() {
        InstallTarget::Version(v) => assert_eq!(v, "2.0.0"),
        other => panic!("expected Version(2.0.0), got {other:?}"),
    }
}

#[test]
fn parse_target_rejects_invalid() {
    assert!(parse_target("").is_err());
    assert!(parse_target("foo").is_err());
    assert!(parse_target("1.2.").is_err());
    assert!(parse_target(".2.3").is_err());
    assert!(parse_target("v1.2.3").is_err());
    assert!(parse_target("stable ").is_err());
}

#[test]
fn is_version_validates_correctly() {
    assert!(is_version("1"));
    assert!(is_version("1.2"));
    assert!(is_version("1.2.3"));
    assert!(is_version("10.20.30"));
    assert!(!is_version(""));
    assert!(!is_version("."));
    assert!(!is_version("1.2."));
    assert!(!is_version(".2.3"));
    assert!(!is_version("v1.2.3"));
    assert!(!is_version("1.a.3"));
}

#[test]
fn release_url_builds_correctly() {
    unsafe {
        std::env::set_var("OMMD_INSTALL_ENDPOINT", "https://example.dev/v1/install");
    }
    assert_eq!(
        release_url(&InstallTarget::Stable),
        "https://example.dev/v1/install/stable"
    );
    assert_eq!(
        release_url(&InstallTarget::Latest),
        "https://example.dev/v1/install/latest"
    );
    assert_eq!(
        release_url(&InstallTarget::Version("1.2.3".to_string())),
        "https://example.dev/v1/install/1.2.3"
    );
    unsafe {
        std::env::remove_var("OMMD_INSTALL_ENDPOINT");
    }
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
fn atomic_replace_with_backup_creates_prev() {
    let dir = tempfile::tempdir().unwrap();
    let install_path = dir.path().join("claude");
    fs::write(&install_path, b"old-version-binary").unwrap();

    let temp = dir.path().join(".ommd-install-1.tmp");
    fs::write(&temp, b"new-version-binary").unwrap();

    let prev = dir.path().join("claude.prev");
    atomic_replace_with_backup(&install_path, &temp, &prev).unwrap();

    // 現行檔已換成新版本。
    assert_eq!(fs::read(&install_path).unwrap(), b"new-version-binary");
    // .prev 備份保留舊版本。
    assert_eq!(fs::read(&prev).unwrap(), b"old-version-binary");
    // 暫存檔已被消耗。
    assert!(!temp.exists());
}

#[test]
fn atomic_replace_failure_leaves_original_intact() {
    let dir = tempfile::tempdir().unwrap();
    let install_path = dir.path().join("claude");
    fs::write(&install_path, b"original").unwrap();

    // temp 路徑位於不存在的目錄，rename 會失敗。
    let temp = dir.path().join("nonexistent").join("temp.bin");
    let prev = dir.path().join("claude.prev");

    let err = atomic_replace_with_backup(&install_path, &temp, &prev).unwrap_err();
    assert!(matches!(err, InstallError::Io(_)));

    // 原始檔未被修改。
    assert_eq!(fs::read(&install_path).unwrap(), b"original");
    assert!(!dir.path().join("claude.prev").exists());
}

#[test]
fn atomic_replace_with_backup_missing_exe_skips_backup() {
    let dir = tempfile::tempdir().unwrap();
    let install_path = dir.path().join("claude");
    assert!(!install_path.exists());

    let temp = dir.path().join(".ommd-install-1.tmp");
    fs::write(&temp, b"new-version-binary").unwrap();

    let prev = dir.path().join("claude.prev");
    atomic_replace_with_backup(&install_path, &temp, &prev).unwrap();

    // 暫存檔更名為現行執行檔，不產生 .prev 備份。
    assert_eq!(fs::read(&install_path).unwrap(), b"new-version-binary");
    assert!(!prev.exists());
    assert!(!temp.exists());
}
