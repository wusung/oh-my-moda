use super::*;
use std::fs;
use std::os::unix::fs::{MetadataExt, symlink};
use std::path::Path;
use tempfile::tempdir;

/// 僅將 `dir` 當作工作目錄根的 Roots（測試用，不動靜態 SESSION_ROOT）。
fn roots_under(dir: &Path) -> Roots {
    Roots { start: dir.to_path_buf(), ..Default::default() }
}

fn pin_of(path: &std::path::Path) -> PinEntry {
    let md = fs::symlink_metadata(path).unwrap();
    PinEntry {
        literal: path.to_string_lossy().to_string(),
        resolved: path.to_path_buf(),
        dev: md.dev(),
        ino: md.ino(),
        nlink: md.nlink(),
    }
}

/// 建立硬連結（此 toolchain `std::os::unix::fs::hard_link` 不可用，改用 libc::link）。
#[cfg(unix)]
fn hard_link(src: &std::path::Path, dst: &std::path::Path) {
    use std::ffi::CString;
    unsafe {
        assert_eq!(
            libc::link(
                CString::new(src.as_os_str().as_encoded_bytes()).unwrap().as_ptr(),
                CString::new(dst.as_os_str().as_encoded_bytes()).unwrap().as_ptr(),
            ),
            0
        );
    }
}

fn table_with(path: &std::path::Path) -> PinnedTable {
    let mut table = PinnedTable::new();
    let entry = pin_of(path);
    table.record(entry.literal.clone(), entry.resolved.clone(), entry.dev, entry.ino, entry.nlink);
    table
}

#[test]
fn a_regular_file_matching_pin_writes_ok() {
    let dir = tempdir().unwrap();
    let target = dir.path().join("target.txt");
    fs::write(&target, "original").unwrap();
    let table = table_with(&target);
    let roots = roots_under(dir.path());
    assert!(pinned_check(&table, target.to_str().unwrap(), &target, &roots).is_ok());
    pinned_write(&table, target.to_str().unwrap(), &target, b"new content", &roots).unwrap();
    assert_eq!(fs::read_to_string(&target).unwrap(), "new content");
}

#[test]
fn target_changed_to_external_symlink_is_refused() {
    let dir = tempdir().unwrap();
    let target = dir.path().join("target.txt");
    fs::write(&target, "original").unwrap();
    let outside = dir.path().join("outside.txt");
    fs::write(&outside, "SECRET").unwrap();
    let table = table_with(&target);
    let roots = roots_under(dir.path());
    std::fs::remove_file(&target).unwrap();
    symlink(&outside, &target).unwrap();
    // 連結目標在工作目錄根外 → 拒絕
    assert!(matches!(
        pinned_check(&table, target.to_str().unwrap(), &target, &roots),
        Err(Refusal::LinkSubstituted)
    ));
    // 外部檔案內容不變
    assert_eq!(fs::read_to_string(&outside).unwrap(), "SECRET");
}

#[test]
fn parent_dir_changed_to_symlink_is_refused() {
    let dir = tempdir().unwrap();
    let sub = dir.path().join("sub");
    fs::create_dir_all(&sub).unwrap();
    let target = sub.join("target.txt");
    fs::write(&target, "original").unwrap();
    let table = table_with(&target);
    let roots = roots_under(dir.path());
    std::fs::remove_file(&target).unwrap();
    let other = dir.path().join("other");
    fs::create_dir(&other).unwrap();
    std::fs::remove_dir(&sub).unwrap();
    symlink(&other, &sub).unwrap();
    assert!(matches!(
        pinned_check(&table, target.to_str().unwrap(), &target, &roots),
        Err(Refusal::LinkSubstituted)
    ));
}

#[test]
fn hard_link_replacement_is_refused() {
    let dir = tempdir().unwrap();
    let target = dir.path().join("target.txt");
    fs::write(&target, "original").unwrap();
    let md = fs::symlink_metadata(&target).unwrap();
    assert_eq!(md.nlink(), 1);
    let mut table = PinnedTable::new();
    table.record(
        target.to_string_lossy().to_string(),
        target.to_path_buf(),
        md.dev(),
        md.ino(),
        md.nlink(),
    );
    let link = dir.path().join("link.txt");
    hard_link(&target, &link); // 現在 inode nlink = 2
    let roots = roots_under(dir.path());
    assert!(matches!(
        pinned_check(&table, target.to_str().unwrap(), &target, &roots),
        Err(Refusal::Replaced)
    ));
}

#[test]
fn hard_link_that_was_pin_at_judge_time_is_allowed() {
    let dir = tempdir().unwrap();
    let target = dir.path().join("target.txt");
    fs::write(&target, "original").unwrap();
    let link = dir.path().join("link.txt");
    hard_link(&target, &link); // 詢問前就是 hard link，nlink = 2
    let table = table_with(&target);
    let roots = roots_under(dir.path());
    assert_eq!(pin_of(&target).nlink, 2);
    assert!(pinned_check(&table, target.to_str().unwrap(), &target, &roots).is_ok());
    pinned_write(&table, target.to_str().unwrap(), &target, b"updated", &roots).unwrap();
    assert_eq!(fs::read_to_string(&target).unwrap(), "updated");
    assert_eq!(fs::read_to_string(&link).unwrap(), "updated"); // 同 inode
}

#[test]
fn new_file_at_symlink_location_is_refused() {
    let dir = tempdir().unwrap();
    let target = dir.path().join("target.txt");
    let outside = dir.path().join("outside.txt");
    fs::write(&outside, "SECRET").unwrap();
    symlink(&outside, &target).unwrap(); // 路徑本身是連結，且指向工作目錄根外
    let table = PinnedTable::new(); // 新檔，無 pin
    let roots = roots_under(dir.path());
    assert!(matches!(
        pinned_check(&table, target.to_str().unwrap(), &target, &roots),
        Err(Refusal::LinkSubstituted)
    ));
    assert_eq!(fs::read_to_string(&outside).unwrap(), "SECRET");
}

#[cfg(unix)]
#[test]
fn fifo_is_refused() {
    use std::ffi::CString;
    let dir = tempdir().unwrap();
    let fifo = dir.path().join("fifo");
    let cpath = CString::new(fifo.as_os_str().as_encoded_bytes()).unwrap();
    unsafe {
        assert_eq!(libc::mkfifo(cpath.as_ptr(), 0o644), 0);
    }
    let table = PinnedTable::new();
    let roots = roots_under(dir.path());
    assert!(matches!(
        pinned_check(&table, fifo.to_str().unwrap(), &fifo, &roots),
        Err(Refusal::SpecialDevice)
    ));
}
