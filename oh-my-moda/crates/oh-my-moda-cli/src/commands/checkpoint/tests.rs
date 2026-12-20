//! `ommd checkpoint` 單元測試（REQ-074）。
//!
//! 所有測試以明確的 tempdir 做為檢查點儲存目錄，不碰 `HOME`／`~/.moda`，
//! 避免平行測試間透過環境變數互相干擾。

use super::*;
use std::fs;
#[cfg(unix)]
use std::os::unix::fs as unix_fs;
use std::path::PathBuf;

fn ckpt_dir(root: &Path) -> PathBuf {
    root.join("checkpoints")
}

fn write_file(root: &Path, name: &str, content: &str) -> PathBuf {
    let p = root.join(name);
    fs::write(&p, content).expect("寫入測試檔案失敗");
    p
}

#[test]
fn create_and_list_roundtrip() {
    let root = tempfile::tempdir().unwrap();
    let dir = ckpt_dir(root.path());
    let file = write_file(root.path(), "a.txt", "v1");
    let uuid = create_at(&dir, "edit a.txt v1", &file).unwrap();

    let list = list_at(&dir);
    assert_eq!(list.len(), 1);
    assert_eq!(list[0].uuid, uuid);
    assert_eq!(list[0].name, "edit a.txt v1");
    assert_eq!(list[0].files.len(), 1);
    assert_eq!(list[0].files[0].path, file.to_str().unwrap());
    assert_eq!(list[0].files[0].content, "v1");
}

#[test]
fn list_empty_shows_no_checkpoints() {
    let root = tempfile::tempdir().unwrap();
    let dir = ckpt_dir(root.path());
    let list = list_at(&dir);
    assert!(list.is_empty());
}

#[test]
fn limit_evicts_oldest_unprotected() {
    let root = tempfile::tempdir().unwrap();
    let dir = ckpt_dir(root.path());
    let file = write_file(root.path(), "a.txt", "v1");
    let mut uuids: Vec<String> = Vec::new();
    for i in 0..101 {
        fs::write(&file, format!("v{i}")).expect("寫入失敗");
        uuids.push(create_at(&dir, format!("c{i}").as_str(), &file).unwrap());
    }
    let list = list_at(&dir);
    assert_eq!(list.len(), 100);
    // 首份快照（第一個）受保護；第 2 個是最舊可回收者，應消失。
    assert!(
        list.iter().any(|c| c.uuid == uuids[0]),
        "首份快照應保留"
    );
    assert!(
        !list.iter().any(|c| c.uuid == uuids[1]),
        "第 2 個檢查點應被回收"
    );
}

#[test]
fn first_snapshot_per_file_retained_under_limit() {
    let root = tempfile::tempdir().unwrap();
    let dir = ckpt_dir(root.path());
    let a = write_file(root.path(), "a.txt", "a");
    let b = write_file(root.path(), "b.txt", "b");
    let mut uuids: Vec<String> = Vec::new();
    for i in 0..101 {
        let f = if i % 2 == 0 { &a } else { &b };
        fs::write(f, format!("v{i}")).expect("寫入失敗");
        uuids.push(create_at(&dir, format!("c{i}").as_str(), f).unwrap());
    }
    let list = list_at(&dir);
    assert_eq!(list.len(), 100);
    // 兩個檔案的首份快照（索引 0、1）皆保留；最舊非首份（索引 2）被回收。
    assert!(list.iter().any(|c| c.uuid == uuids[0]));
    assert!(list.iter().any(|c| c.uuid == uuids[1]));
    assert!(!list.iter().any(|c| c.uuid == uuids[2]));
}

#[test]
fn restore_writes_snapshot_content() {
    let root = tempfile::tempdir().unwrap();
    let file = write_file(root.path(), "a.txt", "v1");
    let uuid = create_at(&ckpt_dir(root.path()), "c1", &file).unwrap();
    fs::write(&file, "v2").expect("寫入失敗");
    assert_eq!(fs::read_to_string(&file).unwrap(), "v2");

    let report = restore_at(&ckpt_dir(root.path()), &uuid).unwrap();
    assert_eq!(report.restored, 1);
    assert_eq!(report.skipped, 0);
    assert_eq!(fs::read_to_string(&file).unwrap(), "v1");
}

// symlink 建立用 unix API（Windows 需特權），僅 unix（D-040）。
#[cfg(unix)]
#[test]
fn restore_symlink_skipped_and_target_untouched() {
    let root = tempfile::tempdir().unwrap();
    let target = write_file(root.path(), "target.txt", "target-content");
    let link = root.path().join("link.txt");
    unix_fs::symlink(&target, &link).expect("建立 symlink 失敗");
    let uuid = create_at(&ckpt_dir(root.path()), "c1", &link).unwrap();
    fs::write(&target, "modified").expect("寫入失敗");

    let report = restore_at(&ckpt_dir(root.path()), &uuid).unwrap();
    assert_eq!(report.skipped, 1);
    assert_eq!(report.restored, 0);
    // symlink 目標不得被寫入：保持 restore 前的內容
    assert_eq!(fs::read_to_string(&target).unwrap(), "modified");
}

#[test]
fn restore_hard_link_skipped() {
    let root = tempfile::tempdir().unwrap();
    let a = write_file(root.path(), "a.txt", "v1");
    let b = root.path().join("b.txt");
    std::fs::hard_link(&a, &b).expect("建立 hard link 失敗");
    fs::write(&b, "v2").expect("寫入失敗");
    let uuid = create_at(&ckpt_dir(root.path()), "c1", &b).unwrap();
    fs::write(&b, "v3").expect("寫入失敗");

    let report = restore_at(&ckpt_dir(root.path()), &uuid).unwrap();
    assert_eq!(report.skipped, 1);
    assert_eq!(report.restored, 0);
    assert_eq!(fs::read_to_string(&b).unwrap(), "v3");
}

#[test]
fn restore_recreates_deleted_file() {
    let root = tempfile::tempdir().unwrap();
    let file = write_file(root.path(), "a.txt", "v1");
    let uuid = create_at(&ckpt_dir(root.path()), "c1", &file).unwrap();
    fs::remove_file(&file).expect("刪除失敗");
    assert!(!file.exists());

    let report = restore_at(&ckpt_dir(root.path()), &uuid).unwrap();
    assert_eq!(report.restored, 1);
    assert!(file.exists());
    assert_eq!(fs::read_to_string(&file).unwrap(), "v1");
}

#[test]
fn restore_write_error_propagated() {
    let root = tempfile::tempdir().unwrap();
    let file = write_file(root.path(), "a.txt", "v1");
    let uuid = create_at(&ckpt_dir(root.path()), "c1", &file).unwrap();
    fs::remove_file(&file).expect("刪除失敗");
    fs::create_dir(&file).expect("建立目錄失敗"); // 路徑為目錄，寫入必失敗

    let err = restore_at(&ckpt_dir(root.path()), &uuid).unwrap_err();
    assert!(!err.is_empty());
}
