use super::*;
use std::fs;
use std::os::unix::fs::{PermissionsExt, symlink};

fn home_with(list: &[u8]) -> tempfile::TempDir {
    let home = tempfile::tempdir().unwrap();
    let path = list_path(home.path());
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, list).unwrap();
    home
}

/// 只移除選中的行，其餘逐位元組不變（含非 UTF-8 的路徑、CR、沒有換行的最後一行）。
#[test]
fn other_lines_are_kept_byte_for_byte() {
    let home = home_with(b"# /a/proj\n\n/a/proj\n/a/proj2\r\n  /a/proj\na/proj\n/a/\xff\n/a/proj/sub\n/a/proj");
    let listed = folders(home.path()).unwrap();
    assert_eq!(listed.len(), 5, "{listed:?}");
    assert_eq!(forget(home.path(), |p| p == Path::new("/a/proj")).unwrap(), 2);
    let list = list_path(home.path());
    assert_eq!(fs::read(&list).unwrap(), b"# /a/proj\n\n/a/proj2\r\n  /a/proj\na/proj\n/a/\xff\n/a/proj/sub\n");
    assert_eq!(forget(home.path(), |_| true).unwrap(), 3);
    assert_eq!(fs::read(&list).unwrap(), b"# /a/proj\n\n  /a/proj\na/proj\n");
}

#[test]
fn nothing_to_remove_leaves_the_file_alone() {
    let home = home_with(b"/a\n");
    let list = list_path(home.path());
    fs::set_permissions(&list, fs::Permissions::from_mode(0o644)).unwrap();
    assert_eq!(forget(home.path(), |_| false).unwrap(), 0);
    assert_eq!(fs::metadata(&list).unwrap().permissions().mode() & 0o777, 0o644);
    fs::remove_file(&list).unwrap();
    assert_eq!(forget(home.path(), |_| true).unwrap(), 0);
    assert!(!list.exists() && folders(home.path()).unwrap().is_empty());
}

#[test]
fn a_linked_list_stays_a_link_and_becomes_private() {
    let home = home_with(b"");
    let (list, real) = (list_path(home.path()), home.path().join("real"));
    fs::remove_file(&list).unwrap();
    fs::write(&real, "/a\n/b\n").unwrap();
    fs::set_permissions(&real, fs::Permissions::from_mode(0o644)).unwrap();
    symlink(&real, &list).unwrap();
    assert_eq!(forget(home.path(), |p| p == Path::new("/a")).unwrap(), 1);
    assert_eq!(fs::read_link(&list).unwrap(), real);
    assert_eq!(fs::read(&real).unwrap(), b"/b\n");
    assert_eq!(fs::metadata(&real).unwrap().permissions().mode() & 0o777, 0o600);
}

#[test]
fn an_unreadable_list_is_an_error() {
    let home = home_with(b"");
    let list = list_path(home.path());
    fs::remove_file(&list).unwrap();
    fs::create_dir(&list).unwrap();
    assert!(folders(home.path()).is_err() && forget(home.path(), |_| true).is_err());
}

#[test]
fn a_parent_folder_still_covers_the_project() {
    let home = home_with(b"");
    let root = home.path().canonicalize().unwrap().join("work");
    let project = root.join("proj");
    fs::create_dir_all(&project).unwrap();
    let own = |p: &Path| p == project;
    let list = |text: String| fs::write(list_path(home.path()), text).unwrap();
    list(format!("{}\n", project.display()));
    assert!(!trusted_without(home.path(), &project, own));
    list(format!("{}\n{}\n", project.display(), root.display()));
    assert!(trusted_without(home.path(), &project, own));
}
