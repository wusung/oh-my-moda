use super::*;
use serde_json::json;
use tempfile::{TempDir, tempdir};

fn setup(content: &Value) -> (TempDir, PathBuf) {
    let home = tempdir().unwrap();
    let path = home.path().join(".claude.json");
    fs::write(&path, content.to_string()).unwrap();
    (home, path)
}

fn read(path: &Path) -> Value {
    serde_json::from_slice(&fs::read(path).unwrap()).unwrap()
}

#[test]
fn missing_file_and_missing_projects_have_no_entries() {
    let (home, path) = setup(&json!({"numStartups": 1}));
    assert_eq!(ClaudeJson::load(&path).unwrap().project_keys().count(), 0);
    assert_eq!(ClaudeJson::load(&home.path().join("none")).unwrap().project_keys().count(), 0);
}

#[test]
fn unreadable_file_is_an_error() {
    let home = tempdir().unwrap();
    let err = ClaudeJson::load(home.path()).unwrap_err();
    assert!(err.contains("failed to read"), "{err}");
}

#[test]
fn nothing_to_remove_leaves_file_alone_without_backup() {
    let (home, path) = setup(&json!({"projects": {"/other": {}}}));
    let before = fs::read(&path).unwrap();
    assert_eq!(remove_project(&path, Path::new("/mine")).unwrap(), None);
    assert_eq!(fs::read(&path).unwrap(), before);
    assert_eq!(fs::read_dir(home.path()).unwrap().count(), 1);
}

#[test]
fn clear_removes_entries_for_paths_that_no_longer_exist() {
    let (_home, path) = setup(&json!({"a": [1], "projects": {"/gone": {}, "relative": {}}}));
    clear_projects(&path).unwrap();
    assert_eq!(read(&path), json!({"a": [1], "projects": {}}));
}

#[test]
fn backup_uses_next_free_number() {
    let (home, path) = setup(&json!({"projects": {"/mine": {}}}));
    let original = fs::read(&path).unwrap();
    fs::write(home.path().join(".claude.json.purge.bak"), "first").unwrap();
    fs::write(home.path().join(".claude.json.purge.bak.1"), "second").unwrap();
    let backup = remove_project(&path, Path::new("/mine")).unwrap();
    assert_eq!(backup, Some(home.path().join(".claude.json.purge.bak.2")));
    let bak = |suffix: &str| fs::read(home.path().join(format!(".claude.json.purge.bak{suffix}"))).unwrap();
    assert_eq!(bak(""), b"first");
    assert_eq!(bak(".1"), b"second");
    assert_eq!(bak(".2"), original);
}

/// The target's directory is read-only, so no temporary file can be created.
#[cfg(unix)]
#[test]
fn failed_write_keeps_original() {
    use std::os::unix::fs::PermissionsExt;
    let (home, real) = setup(&json!({"a": 1, "projects": {"/mine": {}}}));
    let before = fs::read(&real).unwrap();
    let link_dir = tempdir().unwrap();
    let link = link_dir.path().join(".claude.json");
    std::os::unix::fs::symlink(&real, &link).unwrap();
    fs::set_permissions(home.path(), fs::Permissions::from_mode(0o555)).unwrap();
    let writable_anyway = fs::write(home.path().join("probe"), "").is_ok(); // root
    let result = remove_project(&link, Path::new("/mine"));
    fs::set_permissions(home.path(), fs::Permissions::from_mode(0o755)).unwrap();
    if writable_anyway {
        return;
    }
    assert!(result.unwrap_err().contains("failed to write"));
    assert_eq!(fs::read(&real).unwrap(), before);
    assert_eq!(fs::read_dir(link_dir.path()).unwrap().count(), 1, "redundant backup left behind");
    assert_eq!(fs::read_dir(home.path()).unwrap().count(), 1);
}

/// Replacing the file fails at the rename step: the temporary file is removed.
#[test]
fn failed_rename_removes_temporary_file() {
    let home = tempdir().unwrap();
    let target = home.path().join("dir");
    fs::create_dir(&target).unwrap();
    let permissions = fs::metadata(&target).unwrap().permissions();
    assert!(replace_file(&target, b"{}", permissions).is_err());
    assert_eq!(fs::read_dir(home.path()).unwrap().count(), 1);
}
