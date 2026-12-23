use super::*;
use std::fs::{create_dir, read_dir, read_link, read_to_string, remove_file, write};

fn dirs() -> (tempfile::TempDir, PathBuf, PathBuf) {
    let temp = tempfile::tempdir().unwrap();
    let base = temp.path().canonicalize().unwrap();
    (temp, base.join("link"), base.join("keep"))
}

#[test]
fn replaced_links_are_restored_and_content_is_kept() {
    let (_temp, link, keep) = dirs();
    let target = Path::new("target");
    symlink(target, &link).unwrap();
    assert_eq!(restore(&link, Some(target), &keep).unwrap(), None);

    remove_file(&link).unwrap();
    write(&link, "new").unwrap();
    let moved = restore(&link, Some(target), &keep).unwrap().unwrap().moved.unwrap();
    assert!(moved.starts_with(&keep) && read_to_string(moved).unwrap() == "new");
    assert_eq!(read_link(&link).unwrap(), target);

    // 換成別的連結或直接刪除：沒有內容要保留。
    remove_file(&link).unwrap();
    symlink("elsewhere", &link).unwrap();
    assert_eq!(restore(&link, Some(target), &keep).unwrap().unwrap().moved, None);
    remove_file(&link).unwrap();
    assert_eq!(restore(&link, Some(target), &keep).unwrap().unwrap().moved, None);
    assert_eq!(read_link(&link).unwrap(), target);
    assert_eq!(read_dir(link.parent().unwrap()).unwrap().count(), 2, "不得留下暫存檔");
}

/// 不能移到 `keep` 時就地改名。
#[test]
fn content_stays_beside_the_link_when_it_cannot_be_moved() {
    let (_temp, link, keep) = dirs();
    write(&keep, "not a directory").unwrap();
    create_dir(&link).unwrap();
    let moved = restore(&link, Some(Path::new("t")), &keep).unwrap().unwrap().moved.unwrap();
    assert!(moved.is_dir() && moved.file_name().unwrap().to_string_lossy().starts_with("link.sandbox-"));
}

#[test]
fn forbidden_links_are_removed_and_other_content_stays() {
    let (_temp, link, keep) = dirs();
    assert_eq!(restore(&link, None, &keep).unwrap(), None);
    create_dir(&link).unwrap();
    assert_eq!(restore(&link, None, &keep).unwrap(), None);
    assert!(link.is_dir());
    std::fs::remove_dir(&link).unwrap();
    symlink("/", &link).unwrap();
    assert!(restore(&link, None, &keep).unwrap().is_some());
    assert!(link.symlink_metadata().is_err());
}

/// 上層已不在原處時，不得經由新的連結改動別處的檔案。
#[test]
fn nothing_is_touched_through_a_moved_parent() {
    let (_temp, link, keep) = dirs();
    let base = link.parent().unwrap();
    create_dir(base.join("other")).unwrap();
    symlink("mine", base.join("other/x")).unwrap();
    symlink("other", base.join("dir")).unwrap();
    for target in [None, Some(Path::new("t"))] {
        assert_eq!(restore(&base.join("dir/x"), target, &keep).unwrap(), None);
        assert_eq!(restore(&base.join("gone/x"), target, &keep).unwrap(), None);
    }
    assert_eq!(read_link(base.join("other/x")).unwrap(), Path::new("mine"));
}

/// 讀不到連結或上層時回錯誤，不當成沒有東西可還原；權限恢復後照常還原。
#[test]
fn unreadable_places_are_errors_until_they_can_be_read() {
    use std::os::unix::fs::PermissionsExt;
    let (_temp, link, keep) = dirs();
    let outer = link.with_file_name("outer");
    std::fs::create_dir_all(outer.join("inner")).unwrap();
    let mode = |mode| std::fs::set_permissions(&outer, std::fs::Permissions::from_mode(mode)).unwrap();
    for link in [outer.join("x"), outer.join("inner/x")] {
        for target in [None, Some(Path::new("t"))] {
            symlink("evil", &link).unwrap();
            mode(0o000);
            let result = restore(&link, target, &keep);
            mode(0o755);
            assert_eq!(result.unwrap_err().kind(), ErrorKind::PermissionDenied, "{link:?} {target:?}");
            assert!(restore(&link, target, &keep).unwrap().is_some());
            assert_eq!(read_link(&link).ok().as_deref(), target);
            let _ = remove_file(&link);
        }
    }
}
