use super::super::{DIR_NAME, SUBAGENTS_DIR_NAME};
use super::*;
use std::os::unix::fs::symlink;

const RESULT: &str = "bash-00000001-0000-4000-8000-000000000000.txt";
const TRANSCRIPT: &str = "agent-00000002-0000-4000-8000-000000000000.jsonl";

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

    fn with_subagents(files: &[&str]) -> Self {
        let s = Self::new();
        fs::write(s.results().join(RESULT), "x").unwrap();
        fs::create_dir(s.subagents()).unwrap();
        for file in files {
            fs::write(s.subagents().join(file), "x").unwrap();
        }
        s
    }

    /// 對兩個目錄各呼叫一次，不論 `inspect` 有沒有列出。
    fn remove(&self) -> bool {
        [self.results(), self.subagents()].map(|dir| remove(&dir).unwrap()).contains(&true)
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
    assert_eq!(s.inspect(), Contents { removable: vec![s.results()], others: false });
    assert!(s.remove());
    assert!(!s.tmp.path().join("s1").exists());
    assert_eq!(fs::read(outside.join("secret")).unwrap(), b"x");
    assert_eq!(s.inspect(), Contents::default());
}

#[test]
fn unknown_content_is_kept_and_reported() {
    let s = Setup::new();
    fs::write(s.results().join("notes.txt"), "mine").unwrap();
    assert_eq!(s.inspect(), Contents { removable: vec![], others: true });
    fs::write(s.results().join(RESULT), "x").unwrap();
    assert_eq!(s.inspect(), Contents { removable: vec![s.results()], others: true });
    assert!(s.remove());
    assert!(!s.results().join(RESULT).exists() && s.results().join("notes.txt").exists());

    fs::remove_dir_all(s.results()).unwrap();
    fs::write(s.tmp.path().join("s1/mine.txt"), "mine").unwrap();
    assert_eq!(s.inspect(), Contents { removable: vec![], others: true });
}

/// `<id>` 或 `tool-results` 本身是連結：不進入，也不刪除。
#[test]
fn linked_directories_are_not_entered() {
    for replaced in ["s1", "s1/tool-results"] {
        let s = Setup::new();
        fs::write(s.results().join(RESULT), "x").unwrap();
        let (link, moved) = (s.tmp.path().join(replaced), s.tmp.path().join("moved"));
        fs::rename(&link, &moved).unwrap();
        symlink(&moved, &link).unwrap();
        assert_eq!(s.inspect(), Contents { removable: vec![], others: true }, "{replaced}");
        assert!(!s.remove());
        let left = if replaced == "s1" { moved.join(DIR_NAME) } else { moved };
        assert!(left.join(RESULT).exists(), "{replaced}");
    }
}

#[test]
fn both_directories_are_removed_with_the_session_directory() {
    let s = Setup::with_subagents(&[TRANSCRIPT]);
    assert_eq!(s.inspect(), Contents { removable: vec![s.results(), s.subagents()], others: false });
    assert!(remove(&s.results()).unwrap());
    assert!(!s.results().exists() && s.subagents().join(TRANSCRIPT).exists(), "只清傳入的目錄");
    assert!(remove(&s.subagents()).unwrap());
    assert!(!s.tmp.path().join("s1").exists());
}

#[test]
fn subagents_alone_are_removed() {
    let s = Setup::with_subagents(&[TRANSCRIPT]);
    fs::remove_dir_all(s.results()).unwrap();
    assert_eq!(s.inspect(), Contents { removable: vec![s.subagents()], others: false });
    assert!(s.remove());
    assert!(!s.tmp.path().join("s1").exists());
}

/// 認不得的檔案保留；同一個目錄中自己的檔案與另一個目錄仍要清理。
#[test]
fn unknown_files_in_subagents_are_kept() {
    let unknown = ["notes.jsonl", "agent-x.jsonl"];
    let s = Setup::with_subagents(&unknown);
    assert_eq!(s.inspect(), Contents { removable: vec![s.results()], others: true });
    fs::write(s.subagents().join(TRANSCRIPT), "x").unwrap();
    assert_eq!(s.inspect(), Contents { removable: vec![s.results(), s.subagents()], others: true });
    assert!(s.remove());
    assert!(!s.results().exists() && !s.subagents().join(TRANSCRIPT).exists());
    assert!(unknown.iter().all(|file| s.subagents().join(file).exists()));
}

/// `subagents` 本身是連結：不進入，也不刪除；`tool-results` 仍要清理。
#[test]
fn linked_subagents_are_not_entered() {
    let s = Setup::with_subagents(&[TRANSCRIPT]);
    let moved = s.tmp.path().join("moved");
    fs::rename(s.subagents(), &moved).unwrap();
    symlink(&moved, s.subagents()).unwrap();
    assert_eq!(s.inspect(), Contents { removable: vec![s.results()], others: true });
    assert!(s.remove());
    assert!(!s.results().exists() && moved.join(TRANSCRIPT).exists());
    assert!(fs::symlink_metadata(s.subagents()).unwrap().is_symlink());
}

#[test]
fn only_the_two_directories_are_accepted() {
    let s = Setup::with_subagents(&[TRANSCRIPT]);
    assert!(remove(&s.tmp.path().join("s1")).is_err());
    assert!(s.subagents().join(TRANSCRIPT).exists());
}
