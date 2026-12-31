use super::*;
use std::path::PathBuf;

#[test]
fn json_mark_is_placeholder() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("ommd.json");
    std::fs::write(&path, b"{}\n \n  \n").unwrap();
    assert!(is_placeholder(&path));
    assert!(!settings_exists(&path));
}

#[test]
fn git_comment_mark_is_placeholder() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("config");
    std::fs::write(&path, b"# ommd sandbox placeholder (safe to delete)\n").unwrap();
    assert!(is_placeholder(&path));
}

#[test]
fn normal_json_is_not_placeholder() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("ommd.json");
    std::fs::write(&path, r#"{"permissions":{"allow":["Read(*)"]}}"#).unwrap());
    assert!(!is_placeholder(&path));
    assert!(settings_exists(&path));
}

#[test]
fn plain_empty_json_is_not_placeholder() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("ommd.json");
    std::fs::write(&path, b"{}\n").unwrap();
    assert!(!is_placeholder(&path));
    assert!(settings_exists(&path));
}

#[test]
fn oversized_content_is_not_placeholder() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("ommd.json");
    std::fs::write(&path, &vec![b'x'; 100]).unwrap();
    assert!(!is_placeholder(&path));
    assert!(settings_exists(&path));
}

#[test]
fn missing_file_is_not_placeholder() {
    let dir = tempfile::tempdir().unwrap();
    let path: PathBuf = dir.path().join("ommd.json");
    assert!(!is_placeholder(&path));
    assert!(!settings_exists(&path));
}

#[test]
fn symlink_is_not_placeholder_even_if_target_matches() {
    let dir = tempfile::tempdir().unwrap();
    let real = dir.path().join("real.json");
    std::fs::write(&real, b"{}\n \n  \n").unwrap();
    let link = dir.path().join("ommd.json");
    #[allow(unused_mut)]
    let _ = std::os::unix::fs::symlink(&real, &link);
    assert!(!is_placeholder(&link));
}
