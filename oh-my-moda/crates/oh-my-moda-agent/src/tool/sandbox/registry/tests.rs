use super::*;
use std::os::unix::fs::symlink;

struct Fixture {
    _temp: tempfile::TempDir,
    base: PathBuf,
}

impl Fixture {
    fn new() -> Self {
        let temp = tempfile::tempdir().unwrap();
        let base = temp.path().canonicalize().unwrap();
        symlink("real", base.join("link")).unwrap();
        Self { _temp: temp, base }
    }

    fn open(&self) -> Registry {
        Registry::open(&self.base.join("state")).unwrap()
    }

    fn register(&self, id: &str, target: &str) {
        self.open().register(id, &[(self.base.join("link"), Some(PathBuf::from(target)))]).unwrap();
    }

    fn swap(&self) {
        std::fs::remove_file(self.base.join("link")).unwrap();
        symlink("evil", self.base.join("link")).unwrap();
    }

    fn target(&self) -> PathBuf {
        std::fs::read_link(self.base.join("link")).unwrap()
    }

    fn file(&self) -> PathBuf {
        self.base.join("state").join(link_registry::FILE_NAME)
    }
}

#[test]
fn the_earliest_target_wins_until_the_last_user_leaves() {
    let f = Fixture::new();
    f.register("a", "real");
    f.swap();
    f.register("b", "evil");
    assert_eq!(f.open().release("a").unwrap().len(), 1);
    assert_eq!(f.target(), Path::new("real"));
    f.swap();
    assert!(f.file().exists());
    assert_eq!(f.open().release("b").unwrap().len(), 1);
    assert_eq!(f.target(), Path::new("real"));
    assert!(!f.file().exists());
}

#[test]
fn only_registrations_without_an_owner_are_recovered() {
    let f = Fixture::new();
    f.register("alive", "real");
    f.swap();
    assert!(f.open().recover(Duration::ZERO).unwrap().is_empty());
    assert_eq!(f.target(), Path::new("evil"));

    // 等不到沙箱結束的命令：ommd 還在，但沙箱的行程都結束後即可處理。
    f.open().abandon("alive").unwrap();
    assert_eq!(f.open().recover(Duration::ZERO).unwrap().len(), 1);
    assert_eq!(f.target(), Path::new("real"));
    assert!(!f.file().exists());
}

/// ommd 已不在，但沙箱的行程還在：不得先還原。
#[test]
fn a_living_sandbox_keeps_its_registration() {
    let f = Fixture::new();
    let id = uuid::Uuid::new_v4().to_string();
    f.register(&id, "real");
    f.open().abandon(&id).unwrap();
    f.swap();
    let mut child = std::process::Command::new("sh").args(["-c", "sleep 60; :", &id]).spawn().unwrap();
    let early = f.open().recover(Duration::from_millis(20)).unwrap();
    let kept = f.file().exists();
    child.kill().unwrap();
    child.wait().unwrap();
    assert!(early.is_empty() && kept);
    assert_eq!(f.open().recover(Duration::ZERO).unwrap().len(), 1);
}

#[test]
fn a_damaged_file_is_never_replaced() {
    let f = Fixture::new();
    f.register("a", "real");
    std::fs::write(f.file(), "{").unwrap();
    let error = Registry::open(&f.base.join("state")).err().unwrap();
    assert_eq!(error.kind(), ErrorKind::InvalidData);
    assert!(error.to_string().contains(&f.file().display().to_string()), "{error}");
    assert_eq!(std::fs::read_to_string(f.file()).unwrap(), "{");
}
