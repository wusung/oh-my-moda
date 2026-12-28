use super::*;

/// SA-353：git 的佔位內容（註解、commondir）也能被其他沙箱認出，且內容正確。
#[test]
fn git_marks_are_written_and_recognized() {
    let dir = tempfile::tempdir().unwrap();
    for (name, mark) in [("commondir", MARK_GIT_COMMONDIR), ("config.worktree", MARK_GIT_COMMENT)] {
        let path = dir.path().join(name);
        let first = Placeholder::create_with(&path, false, mark).unwrap();
        assert_eq!(std::fs::read(&path).unwrap(), mark);
        let second = Placeholder::join(&path).unwrap().expect("認得 git 佔位檔");
        first.release();
        second.release();
        assert!(!path.exists());
    }
}

#[test]
fn the_last_user_removes_the_file() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("ommd.json");
    let first = Placeholder::create(&path, false).unwrap();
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
    assert_eq!(Placeholder::create(&path, false).err().unwrap().kind(), ErrorKind::Interrupted);
    std::fs::remove_file(&path).unwrap();

    let placeholder = Placeholder::create(&path, false).unwrap();
    std::fs::write(&path, "{\"model\":1}").unwrap();
    placeholder.release();
    assert_eq!(std::fs::read_to_string(&path).unwrap(), "{\"model\":1}");

    let sub = dir.path().join(".claude");
    let placeholder = Placeholder::create(&sub, true).unwrap();
    std::fs::write(sub.join("x"), "").unwrap();
    placeholder.release();
    assert!(sub.join("x").exists());
}

/// 異常結束留下的佔位檔由下一個使用者清除。
#[test]
fn leftovers_are_adopted() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("ommd.json");
    drop(Placeholder::create(&path, false).unwrap());
    assert!(path.exists());
    Placeholder::join(&path).unwrap().unwrap().release();
    assert!(!path.exists());
}

/// 上層目錄被換成連結：不在連結的目標建立，之後也不刪除別處的檔案。
#[test]
fn a_replaced_parent_is_never_followed() {
    let dir = tempfile::tempdir().unwrap();
    let base = dir.path().canonicalize().unwrap();
    for name in ["w", "outside"] {
        std::fs::create_dir(base.join(name)).unwrap();
    }
    let placeholders = [("s.json", false), ("d", true)].map(|(name, dir)| Placeholder::create(&base.join("w").join(name), dir).unwrap());
    std::fs::rename(base.join("w"), base.join("old")).unwrap();
    std::os::unix::fs::symlink("outside", base.join("w")).unwrap();
    for (name, dir) in [("s.json", false), ("d", true)] {
        assert_eq!(Placeholder::create(&base.join("w").join(name), dir).err().unwrap().kind(), ErrorKind::Interrupted);
    }
    assert_eq!(Placeholder::join(&base.join("w/s.json")).err().unwrap().kind(), ErrorKind::Interrupted);
    assert_eq!(std::fs::read_dir(base.join("outside")).unwrap().count(), 0);
    std::fs::create_dir(base.join("outside/d")).unwrap();
    placeholders.into_iter().for_each(Placeholder::release);
    assert_eq!(std::fs::read_dir(base.join("old")).unwrap().count(), 0);
    assert!(base.join("outside/d").exists());
}
