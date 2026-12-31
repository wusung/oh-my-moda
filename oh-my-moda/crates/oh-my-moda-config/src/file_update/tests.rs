use super::*;
use std::os::unix::fs::{PermissionsExt, symlink};
use tempfile::tempdir;

const SHORT: Duration = Duration::from_millis(50);

/// 同一個目錄互斥，經由符號連結也一樣；釋放後可以取得。別的目錄不受影響。
#[test]
fn lock_excludes_other_holders_of_the_same_file() {
    let (dir, other) = (tempdir().unwrap(), tempdir().unwrap());
    let file = dir.path().join("state.json");
    fs::write(&file, "{}").unwrap();
    let link = other.path().join("link.json");
    symlink(&file, &link).unwrap();

    let held = lock(&file).unwrap();
    for path in [&file, &link] {
        assert_eq!(lock_within(path, SHORT).unwrap_err().kind(), ErrorKind::TimedOut, "{}", path.display());
    }
    drop(lock_within(&other.path().join("else.json"), SHORT).unwrap());
    drop(held);
    drop(lock_within(&link, SHORT).unwrap());
    assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 1, "不留下鎖檔");
}

#[test]
fn a_missing_directory_needs_no_lock() {
    let dir = tempdir().unwrap();
    drop(lock_within(&dir.path().join("none/state.json"), SHORT).unwrap());
}

#[test]
fn replace_keeps_a_file_changed_in_the_meantime() {
    let dir = tempdir().unwrap();
    let file = dir.path().join("f");
    fs::write(&file, "theirs").unwrap();
    assert!(!replace_if_unchanged(&file, b"old", b"new", None).unwrap());
    assert_eq!(fs::read(&file).unwrap(), b"theirs");
    assert!(replace_if_unchanged(&file, b"theirs", b"new", None).unwrap());
    assert_eq!(fs::read(&file).unwrap(), b"new");
    assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 1, "不留下暫存檔");
}

#[test]
fn replace_sets_the_mode() {
    let dir = tempdir().unwrap();
    let file = dir.path().join("f");
    fs::write(&file, "").unwrap();
    for (wanted, mode) in [(Some(0o640), 0o640), (None, 0o600)] {
        assert!(replace_if_unchanged(&file, b"", b"", wanted.map(Permissions::from_mode)).unwrap());
        assert_eq!(fs::metadata(&file).unwrap().permissions().mode() & 0o777, mode);
    }
}

#[test]
fn failed_replace_leaves_nothing_behind() {
    let dir = tempdir().unwrap();
    let target = dir.path().join("dir");
    fs::create_dir(&target).unwrap();
    assert!(replace_if_unchanged(&target, b"", b"{}", None).is_err());
    assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 1);
}

/// 檔案第一次被別人改過時重試，一直被改時回報錯誤。
#[test]
fn locked_retries_a_changed_file_a_few_times() {
    let dir = tempdir().unwrap();
    let file = dir.path().join("f");
    let mut calls = 0;
    let done = locked(&file, || {
        calls += 1;
        Ok((calls == 2).then_some(calls))
    });
    assert_eq!(done.unwrap(), 2);
    let err = locked(&file, || Ok(None::<()>)).unwrap_err();
    assert_eq!(err.kind(), ErrorKind::ResourceBusy);
}
