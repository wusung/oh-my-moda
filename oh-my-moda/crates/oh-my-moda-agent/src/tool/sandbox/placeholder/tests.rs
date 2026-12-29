use super::*;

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

/// SA-353 點 3：目錄佔位只有建立者在最後離開時刪除，`GitDir` 與 `Dir` 相同；加入者不論先後都不刪。
/// 反向驗證：若加入者可刪（舊的 `join_dir(path, removable)` 以 `GitDir` 傳 `true`），建立者先離開後的第二段斷言失敗。
#[test]
fn directory_placeholders_survive_while_another_holder_remains() {
    for mark in [Mark::GitDir, Mark::Dir] {
        // 建立者先離開：加入者仍持有，目錄留下；加入者離開也不刪。
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("modules");
        let creator = Placeholder::create(&path, mark).unwrap();
        let joiner = Placeholder::join_dir(&path).unwrap().expect("空目錄可加入");
        creator.release();
        assert!(path.is_dir(), "{mark:?}：加入者仍持有，目錄不得消失");
        joiner.release();
        assert!(path.is_dir(), "{mark:?}：加入者不刪除，目錄留下");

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
