use super::*;
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread;

/// SA-353：git 的佔位內容（註解、commondir）也能被其他沙箱認出，且內容正確。
#[test]
fn git_marks_are_written_and_recognized() {
    let dir = tempfile::tempdir().unwrap();
    for (name, mark) in [("commondir", Mark::GitCommonDir), ("config.worktree", Mark::GitComment)] {
        let path = dir.path().join(name);
        let first = Placeholder::create(&path, mark).unwrap();
        assert_eq!(std::fs::read(&path).unwrap(), mark.content().unwrap());
        let second = Placeholder::join(&path).unwrap().expect("認得 git 佔位檔");
        first.release();
        assert!(path.exists(), "還有人使用");
        second.release();
        assert!(!path.exists());
    }
}

#[test]
fn the_last_user_removes_the_file() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("ommd.json");
    let first = Placeholder::create(&path, Mark::Json).unwrap();
    assert!(serde_json::from_slice::<serde_json::Value>(&std::fs::read(&path).unwrap()).unwrap().as_object().unwrap().is_empty());
    let second = Placeholder::join(&path).unwrap().expect("認得佔位檔");
    first.release();
    assert!(path.exists(), "還有人使用");
    second.release();
    assert!(!path.exists());
}

#[test]
fn real_content_is_never_removed() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("ommd.json");
    std::fs::write(&path, "{}").unwrap();
    assert!(Placeholder::join(&path).unwrap().is_none());
    assert_eq!(Placeholder::create(&path, Mark::Json).err().unwrap().kind(), ErrorKind::Interrupted);
    std::fs::remove_file(&path).unwrap();

    let placeholder = Placeholder::create(&path, Mark::Json).unwrap();
    std::fs::write(&path, "{\"model\":1}").unwrap();
    placeholder.release();
    assert_eq!(std::fs::read_to_string(&path).unwrap(), "{\"model\":1}");

    let sub = dir.path().join(".claude");
    let placeholder = Placeholder::create(&sub, Mark::Dir).unwrap();
    std::fs::write(sub.join("x"), "").unwrap();
    placeholder.release();
    assert!(sub.join("x").exists());
}

/// 異常結束留下的佔位檔由下一個使用者清除。
#[test]
fn leftovers_are_adopted() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("ommd.json");
    drop(Placeholder::create(&path, Mark::Json).unwrap());
    assert!(path.exists());
    Placeholder::join(&path).unwrap().unwrap().release();
    assert!(!path.exists());
}

/// leftovers_are_adopted：另一個執行緒持續啟動子行程（/bin/true）時，重複 50 次都不留殘留。
/// 驗證 D-254：子行程在 exec 前短暫共用 flock，release 取不到獨佔鎖就不刪；
/// 修正後以 Drop LOCK_UN 並同一節點重試，不留殘留。
#[test]
fn leftovers_are_adopted_under_concurrent_subprocesses() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("ommd.json");

    let stop = Arc::new(AtomicBool::new(false));
    let stop_clone = stop.clone();
    let bg = thread::spawn(move || {
        while !stop_clone.load(Ordering::Relaxed) {
            let _ = Command::new("/bin/true").status();
        }
    });

    for i in 0..50 {
        drop(Placeholder::create(&path, Mark::Json).unwrap());
        assert!(path.exists(), "第 {i} 次：佔位檔應存在");
        let p = Placeholder::join(&path).unwrap().expect("join 應認得佔位檔");
        p.release();
        assert!(!path.exists(), "第 {i} 次後仍有殘留");
    }

    stop.store(true, Ordering::Relaxed);
    let _ = bg.join();
}

/// 測試環境必須支援 xattr；不支援時明確失敗，不可略過。
#[test]
fn xattr_is_supported_on_this_environment() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("xattr_test_dir");
    std::fs::create_dir(&path).unwrap();
    let file = std::fs::File::open(&path).unwrap();
    set_mark(&file);
    assert!(
        has_mark(&file),
        "環境不支援 xattr user.ommd.sandbox，無法執行 D-254 目錄標記"
    );
    remove_mark(&file);
    assert!(!has_mark(&file));
}

/// SA-353 點 3：目錄佔位只有建立者在最後離開時刪除，`GitDir` 與 `Dir` 相同；加入者若是最後離開且目錄有 ommd 標記則會刪除。
/// 反向驗證：舊規則以 `join_dir(path, removable)` 傳 `true` 讓加入者可刪，建立者先離開後的第二段斷言會失敗。
#[test]
fn directory_placeholders_survive_while_another_holder_remains() {
    for mark in [Mark::GitDir, Mark::Dir] {
        // 建立者先離開：加入者仍持有，目錄留下；加入者最後離開且有標記，目錄刪除。
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("modules");
        let creator = Placeholder::create(&path, mark).unwrap();
        let joiner = Placeholder::join_dir(&path).unwrap().expect("空目錄可加入");
        creator.release();
        assert!(path.is_dir(), "{mark:?}：加入者仍持有，目錄不得消失");
        joiner.release();
        assert!(!path.exists(), "{mark:?}：加入者最後離開，目錄刪除");

        // 加入者先離開，建立者最後離開：刪除。
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("modules");
        let creator = Placeholder::create(&path, mark).unwrap();
        let joiner = Placeholder::join_dir(&path).unwrap().expect("空目錄可加入");
        joiner.release();
        assert!(path.is_dir(), "{mark:?}：建立者仍持有，目錄不得消失");
        creator.release();
        assert!(!path.exists(), "{mark:?}：建立者最後離開，目錄刪除");
    }
}

/// 有東西的目錄不加入，也不因此被刪除。
#[test]
fn non_empty_directories_are_not_joined() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("hooks");
    std::fs::create_dir(&path).unwrap();
    std::fs::write(path.join("post-commit"), "").unwrap();
    assert!(Placeholder::join_dir(&path).unwrap().is_none());
    assert!(path.join("post-commit").exists());
}

/// SA-353 點 3：使用者自己的空目錄（`hooks`、`worktrees`、`modules`）：加入只持鎖，最後離開也不刪。
/// 反向驗證：若加入者可刪，三個名稱中的目錄會在 `release` 後消失，本測試失敗。
#[test]
fn a_users_empty_directory_is_never_removed() {
    for name in ["hooks", "worktrees", "modules"] {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join(name);
        std::fs::create_dir(&path).unwrap();
        let joiner = Placeholder::join_dir(&path).unwrap().expect("空目錄可加入");
        joiner.release();
        assert!(path.is_dir(), "{name}：使用者的空目錄不得被刪除");
    }
}

/// 上層目錄被換成連結：不在連結的目標建立，之後也不刪除別處的檔案。
#[test]
fn a_replaced_parent_is_never_followed() {
    let dir = tempfile::tempdir().unwrap();
    let base = dir.path().canonicalize().unwrap();
    for name in ["w", "outside"] {
        std::fs::create_dir(base.join(name)).unwrap();
    }
    let placeholders = [("s.json", Mark::Json), ("d", Mark::Dir)].map(|(name, mark)| Placeholder::create(&base.join("w").join(name), mark).unwrap());
    std::fs::rename(base.join("w"), base.join("old")).unwrap();
    std::os::unix::fs::symlink("outside", base.join("w")).unwrap();
    for (name, mark) in [("s.json", Mark::Json), ("d", Mark::Dir)] {
        assert_eq!(Placeholder::create(&base.join("w").join(name), mark).err().unwrap().kind(), ErrorKind::Interrupted);
    }
    assert_eq!(Placeholder::join(&base.join("w/s.json")).err().unwrap().kind(), ErrorKind::Interrupted);
    assert_eq!(std::fs::read_dir(base.join("outside")).unwrap().count(), 0);
    std::fs::create_dir(base.join("outside/d")).unwrap();
    placeholders.into_iter().for_each(Placeholder::release);
    assert_eq!(std::fs::read_dir(base.join("old")).unwrap().count(), 0);
    assert!(base.join("outside/d").exists());
}

<<<<<<< HEAD
/// D-433：`~/.ssh` 的佔位只有擁有者可進入，其他目錄佔位不受影響。
#[test]
fn d433_only_the_private_dir_is_owner_only() {
    use std::os::unix::fs::PermissionsExt;
    let dir = tempfile::tempdir().unwrap();
    let base = dir.path().canonicalize().unwrap();
    let mode = |name: &str, mark| {
        let held = Placeholder::create(&base.join(name), mark).unwrap();
        let mode = std::fs::metadata(base.join(name)).unwrap().permissions().mode() & 0o777;
        held.release();
        mode
    };
    assert_eq!(mode("private", Mark::PrivateDir), 0o700);
    assert_ne!(mode("plain", Mark::Dir), 0o700);
}

/// D-375：持有佔位期間主機端寫得進去，寫入的內容在佔位釋放後仍在；沒有寫入時佔位照常刪除。
#[test]
fn d375_a_written_placeholder_survives_release() {
    let dir = tempfile::tempdir().unwrap();
    let base = dir.path().canonicalize().unwrap();
    for write in [true, false] {
        let path = base.join(format!("s-{write}.json"));
        let held = Placeholder::create(&path, Mark::Json).unwrap();
        if write {
            assert!(oh_my_moda_config::file_update::in_place::overwrite(&path, b"{\"a\":1}", None).unwrap());
        }
        held.release();
        assert_eq!(std::fs::read(&path).ok(), write.then(|| b"{\"a\":1}".to_vec()));
    }
}
