use super::*;
use std::fs::{create_dir_all, write};

/// 手工建立（不呼叫 git）：主 `main/.git`、linked worktree `wt`。
struct Fixture(tempfile::TempDir);

impl Fixture {
    fn new() -> Self {
        let f = Self(tempfile::tempdir().unwrap());
        for d in ["main/.git/HEAD", "main/.git/objects", "main/.git/refs", "wt", "main/.git/worktrees/wt"] {
            let p = f.root().join(d);
            if d.ends_with("HEAD") {
                write(&p, "ref: refs/heads/main\n").unwrap();
            } else {
                create_dir_all(&p).unwrap();
            }
        }
        f.write("wt/.git", &format!("gitdir: {}\n", f.root().join("main/.git/worktrees/wt").display()));
        f.write("main/.git/worktrees/wt/gitdir", &format!("{}\n", f.root().join("wt/.git").display()));
        f.write("main/.git/worktrees/wt/commondir", "../..\n");
        f
    }

    fn root(&self) -> PathBuf {
        self.0.path().canonicalize().unwrap()
    }

    fn write(&self, rel: &str, text: &str) {
        write(self.root().join(rel), text).unwrap();
    }

    fn detect(&self) -> Option<(PathBuf, PathBuf)> {
        linked_worktree(&self.root().join("wt"))
    }
}

#[test]
fn a_consistent_linked_worktree_is_detected() {
    let f = Fixture::new();
    let (main, own) = f.detect().expect("detected");
    assert_eq!(main, f.root().join("main/.git"));
    assert_eq!(own, f.root().join("main/.git/worktrees/wt"));
}

#[test]
fn a_bare_main_directory_with_another_name_is_detected() {
    let f = Fixture::new();
    std::fs::rename(f.root().join("main/.git"), f.root().join("bare.git")).unwrap();
    f.write("wt/.git", &format!("gitdir: {}\n", f.root().join("bare.git/worktrees/wt").display()));
    f.write("bare.git/worktrees/wt/gitdir", &format!("{}\n", f.root().join("wt/.git").display()));
    f.write("bare.git/worktrees/wt/commondir", "../..\n");
    assert_eq!(f.detect().map(|(main, _)| main), Some(f.root().join("bare.git")));
}

#[test]
fn a_dotgit_directory_is_not_a_worktree() {
    let f = Fixture::new();
    std::fs::remove_file(f.root().join("wt/.git")).unwrap();
    create_dir_all(f.root().join("wt/.git")).unwrap();
    assert!(f.detect().is_none());
}

#[cfg(unix)]
#[test]
fn a_symlinked_dotgit_file_is_not_followed() {
    let f = Fixture::new();
    std::fs::rename(f.root().join("wt/.git"), f.root().join("real-gitfile")).unwrap();
    std::os::unix::fs::symlink(f.root().join("real-gitfile"), f.root().join("wt/.git")).unwrap();
    assert!(f.detect().is_none());
}

#[test]
fn a_gitdir_that_does_not_point_back_is_rejected() {
    let f = Fixture::new();
    f.write("main/.git/worktrees/wt/gitdir", &format!("{}\n", f.root().join("elsewhere/.git").display()));
    assert!(f.detect().is_none());
}

#[test]
fn a_commondir_that_is_not_the_main_directory_is_rejected() {
    let f = Fixture::new();
    create_dir_all(f.root().join("other")).unwrap();
    f.write("main/.git/worktrees/wt/commondir", "../../../other\n");
    assert!(f.detect().is_none());
}

#[test]
fn a_main_directory_without_head_is_rejected() {
    let f = Fixture::new();
    std::fs::remove_file(f.root().join("main/.git/HEAD")).unwrap();
    assert!(f.detect().is_none());
}

#[test]
fn the_pointer_must_be_under_worktrees() {
    let f = Fixture::new();
    f.write("wt/.git", &format!("gitdir: {}\n", f.root().join("main/.git/modules/wt").display()));
    assert!(f.detect().is_none());
}

#[test]
fn a_gitdir_protects_config_hooks_and_existing_registry_entries() {
    let f = Fixture::new();
    let g = f.root().join("main/.git");
    let p = protected_in_gitdir(&g);
    // 不存在的 config 與 hooks 仍列入（既有行為）；worktrees 存在所以列入；config.worktree 不存在所以不列。
    for file in ["config", "hooks", "worktrees"] {
        assert!(p.contains(&g.join(file)), "{file}");
    }
    assert!(!p.contains(&g.join("config.worktree")) && !p.contains(&g.join("modules")));
    assert_eq!(protected_in_worktree(&f.root().join("main/.git/worktrees/wt")).len(), 3);
}
