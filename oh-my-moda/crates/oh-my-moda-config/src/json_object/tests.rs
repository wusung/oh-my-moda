#[cfg(unix)]
#[test]
fn a_dangling_link_is_kept_and_the_target_is_private() {
    use std::os::unix::fs::PermissionsExt;
    let dir = tempfile::tempdir().unwrap();
    let (link, target) = (dir.path().join("settings.json"), dir.path().join("real.json"));
    std::os::unix::fs::symlink(&target, &link).unwrap();
    super::write_file(dir.path(), &link, &serde_json::Map::new()).unwrap();
    assert!(std::fs::symlink_metadata(&link).unwrap().file_type().is_symlink());
    assert_eq!(std::fs::metadata(&target).unwrap().permissions().mode() & 0o777, 0o600);
}
