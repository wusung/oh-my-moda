use super::*;
use std::os::unix::fs::symlink;

const RESULT: &str = "bash-00000001-0000-4000-8000-000000000000.txt";

struct Setup {
    tmp: tempfile::TempDir,
}

impl Setup {
    fn new() -> Self {
        let tmp = tempfile::tempdir().unwrap();
        fs::create_dir_all(tmp.path().join("s1").join(DIR_NAME)).unwrap();
        Self { tmp }
    }

    fn results(&self) -> PathBuf {
        self.tmp.path().join("s1").join(DIR_NAME)
    }

    fn subagents(&self) -> PathBuf {
        self.tmp.path().join("s1").join(SUBAGENTS_DIR_NAME)
    }

    fn inspect(&self) -> Contents {
        inspect(self.tmp.path(), "s1").unwrap()
    }
}

#[test]
fn own_files_and_links_are_removed_and_targets_kept() {
    let s = Setup::new();
    let outside = s.tmp.path().join("outside");
    fs::create_dir(&outside).unwrap();
    fs::write(outside.join("secret"), "x").unwrap();
    fs::write(s.results().join(RESULT), "x").unwrap();
    symlink(outside.join("secret"), s.results().join("link")).unwrap();
    symlink(&outside, s.results().join("dir-link")).unwrap();
    symlink("/nonexistent", s.results().join("broken")).unwrap();
    assert_eq!(
        s.inspect(),
        Contents { removable: vec![s.results()], others: false }
    );
    assert!(remove(s.tmp.path(), "s1").unwrap());
    assert!(!s.tmp.path().join("s1").exists());
    assert_eq!(fs::read(outside.join("secret")).unwrap(), b"x");
    assert_eq!(s.inspect(), Contents::default());
}

#[test]
fn unknown_content_is_kept_and_reported() {
    let s = Setup::new();
    fs::write(s.results().join("notes.txt"), "mine").unwrap();
    assert_eq!(
        s.inspect(),
        Contents { removable: vec![], others: true }
    );
    fs::write(s.results().join(RESULT), "x").unwrap();
    // 同一個目錄內既有 ommd 檔也有他人檔：不列入 removable，但 others 為真。
    assert_eq!(
        s.inspect(),
        Contents { removable: vec![], others: true }
    );
    assert!(remove(s.tmp.path(), "s1").unwrap());
    assert!(!s.results().join(RESULT).exists() && s.results().join("notes.txt").exists());

    fs::remove_dir_all(s.results()).unwrap();
    fs::write(s.tmp.path().join("s1/mine.txt"), "mine").unwrap();
    assert_eq!(
        s.inspect(),
        Contents { removable: vec![], others: true }
    );
}

#[test]
fn linked_directories_are_not_entered() {
    for replaced in ["s1", "s1/tool-results"] {
        let s = Setup::new();
        fs::write(s.results().join(RESULT), "x").unwrap();
        let (link, moved) = (s.tmp.path().join(replaced), s.tmp.path().join("moved"));
        fs::rename(&link, &moved).unwrap();
        symlink(&moved, &link).unwrap();
        assert_eq!(
            s.inspect(),
            Contents { removable: vec![], others: true },
            "{replaced}"
        );
        assert!(!remove(s.tmp.path(), "s1").unwrap());
        let left = if replaced == "s1" { moved.join(DIR_NAME) } else { moved };
        assert!(left.join(RESULT).exists(), "{replaced}");
    }
}

/// 只有 `subagents` 有資料：可刪。
#[test]
fn subagents_only_is_removable() {
    let s = Setup::new();
    fs::create_dir_all(s.subagents()).unwrap();
    fs::write(
        s.subagents().join("agent-00000000-0000-4000-8000-000000000000.jsonl"),
        "x",
    )
    .unwrap();
    assert_eq!(
        s.inspect(),
        Contents { removable: vec![s.subagents()], others: false }
    );
    assert!(remove(s.tmp.path(), "s1").unwrap());
    assert!(!s.subagents().exists());
}

/// 兩個目錄都有資料：都可刪。
#[test]
fn both_dirs_are_removable() {
    let s = Setup::new();
    fs::write(s.results().join(RESULT), "x").unwrap();
    fs::create_dir_all(s.subagents()).unwrap();
    fs::write(
        s.subagents().join("agent-00000000-0000-4000-8000-000000000000.jsonl"),
        "x",
    )
    .unwrap();
    assert_eq!(
        s.inspect(),
        Contents {
            removable: vec![s.results(), s.subagents()],
            others: false,
        }
    );
    assert!(remove(s.tmp.path(), "s1").unwrap());
    assert!(!s.tmp.path().join("s1").exists());
}

/// `subagents` 內有他人檔與自己檔：不列入 removable，others 為真，`tool-results` 仍清掉。
#[test]
fn subagents_mixed_content_keeps_tool_results_cleaned() {
    let s = Setup::new();
    fs::write(s.results().join(RESULT), "x").unwrap();
    fs::create_dir_all(s.subagents()).unwrap();
    fs::write(s.subagents().join("notes.jsonl"), "mine").unwrap();
    fs::write(
        s.subagents().join("agent-00000000-0000-4000-8000-000000000000.jsonl"),
        "x",
    )
    .unwrap();
    assert_eq!(
        s.inspect(),
        Contents {
            removable: vec![s.results()],
            others: true,
        }
    );
    assert!(remove(s.tmp.path(), "s1").unwrap());
    assert!(!s.results().join(RESULT).exists());
    assert!(s.subagents().join("notes.jsonl").exists());
    assert!(!s.subagents().join("agent-00000000-0000-4000-8000-000000000000.jsonl").exists());
}

/// `subagents` 本身是符號連結：不進入，也不刪除。
#[test]
fn subagents_symlink_is_not_entered() {
    let s = Setup::new();
    fs::write(s.results().join(RESULT), "x").unwrap();
    let target = s.tmp.path().join("moved");
    fs::create_dir_all(&target).unwrap();
    fs::write(target.join("agent-00000000-0000-4000-8000-000000000000.jsonl"), "x").unwrap();
    let link = s.tmp.path().join("s1").join(SUBAGENTS_DIR_NAME);
    symlink(&target, &link).unwrap();
    assert_eq!(
        s.inspect(),
        Contents { removable: vec![s.results()], others: false }
    );
    assert!(remove(s.tmp.path(), "s1").unwrap());
    assert!(!s.tmp.path().join("s1").exists());
    assert_eq!(fs::read(target.join("agent-00000000-0000-4000-8000-000000000000.jsonl")).unwrap(), b"x");
}

/// `<id>` 或 `subagents` 是連結：不進入，也不刪除（`<id>` 層）。
#[test]
fn linked_id_dir_is_not_entered() {
    let s = Setup::new();
    fs::write(s.results().join(RESULT), "x").unwrap();
    let moved = s.tmp.path().join("moved");
    fs::rename(s.tmp.path().join("s1"), &moved).unwrap();
    symlink(&moved, s.tmp.path().join("s1")).unwrap();
    assert_eq!(s.inspect(), Contents { removable: vec![], others: true });
    assert!(!remove(s.tmp.path(), "s1").unwrap());
    assert!(moved.join(DIR_NAME).join(RESULT).exists());
}
