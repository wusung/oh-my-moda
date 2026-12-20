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
fn version_prefix_rejects_non_version_bodies() {
    assert!(is_version_prefix("2.1.352"));
    assert!(is_version_prefix("2.1.352-beta.1"));
    assert!(!is_version_prefix("2.1"));
    assert!(!is_version_prefix("<html>error</html>"));
    assert!(!is_version_prefix("2.1.3 extra"));
    assert!(!is_version_prefix(""));
}

#[test]
fn platform_string_matches_manifest_keys() {
    assert_eq!(platform_string("linux", "x64", false), "linux-x64");
    assert_eq!(platform_string("linux", "arm64", true), "linux-arm64-musl");
    assert_eq!(platform_string("darwin", "arm64", false), "darwin-arm64");
}

#[test]
fn layout_follows_claude_code_native_paths() {
    let l = InstallLayout::under(Path::new("/h"));
    assert_eq!(l.versions_dir, PathBuf::from("/h/.local/share/claude/versions"));
    assert_eq!(l.launcher, PathBuf::from("/h/.local/bin/claude"));
}

#[cfg(unix)]
#[test]
fn switch_launcher_creates_then_replaces_symlink() {
    let dir = tempfile::tempdir().unwrap();
    let v1 = dir.path().join("v1");
    let v2 = dir.path().join("v2");
    fs::write(&v1, b"one").unwrap();
    fs::write(&v2, b"two").unwrap();
    let launcher = dir.path().join("bin").join("claude");

    // 首次安裝：launcher 不存在。
    switch_launcher(&launcher, &v1).unwrap();
    assert_eq!(fs::read_link(&launcher).unwrap(), v1);

    // 更新安裝：覆蓋既有 symlink。
    switch_launcher(&launcher, &v2).unwrap();
    assert_eq!(fs::read_link(&launcher).unwrap(), v2);
    assert_eq!(fs::read(&launcher).unwrap(), b"two");
    // 不留暫存 symlink。
    let leftovers: Vec<_> = fs::read_dir(launcher.parent().unwrap())
        .unwrap()
        .filter_map(|e| e.ok())
        .filter(|e| e.file_name().to_string_lossy().ends_with(".tmp"))
        .collect();
    assert!(leftovers.is_empty());
}
