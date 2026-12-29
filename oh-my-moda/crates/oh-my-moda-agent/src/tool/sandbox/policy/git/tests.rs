use super::*;
use std::fs::{create_dir_all, write};

/// 手工建立（不呼叫 git）：主 `main/.git`、linked worktree `wt`。
struct Fixture(tempfile::TempDir);

impl Fixture {
    fn new() -> Self {
        let f = Self(tempfile::tempdir().unwrap());
        for d in ["main/.git/objects", "main/.git/refs", "wt", "main/.git/worktrees/wt"] {
            create_dir_all(f.root().join(d)).unwrap();
        }
        write(f.root().join("main/.git/HEAD"), "ref: refs/heads/main\n").unwrap();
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
fn a_gitdir_protects_registry_hooks_and_config_even_when_missing() {
    let f = Fixture::new();
    let g = f.root().join("main/.git");
    let marked = protected_in_gitdir(&g);
    assert!(marked.contains(&(g.join("hooks"), Mark::GitDir)) && marked.contains(&(g.join("commondir"), Mark::GitCommonDir)));
    let p: Vec<PathBuf> = marked.into_iter().map(|(path, _)| path).collect();
    for file in ["config", "config.worktree", "commondir", "hooks", "worktrees", "modules"] {
        assert!(p.contains(&g.join(file)), "{file}");
    }
    // objects/info 不存在：alternates 不列（整個目錄唯讀會讓 git gc 失敗）。
    assert!(!p.contains(&g.join("objects/info/alternates")));
    create_dir_all(g.join("objects/info")).unwrap();
    assert!(protected_in_gitdir(&g).iter().any(|(path, _)| *path == g.join("objects/info/alternates")));
    assert_eq!(protected_in_worktree(&f.root().join("main/.git/worktrees/wt")).len(), 4);
}

#[test]
fn a_relative_pointer_resolves_against_the_worktree_directory() {
    let f = Fixture::new();
    f.write("wt/.git", "gitdir: ../main/.git/worktrees/wt\n");
    assert_eq!(f.detect().map(|(main, _)| main), Some(f.root().join("main/.git")));
}

#[test]
fn a_relative_backpointer_resolves_against_the_worktree_registry() {
    let f = Fixture::new();
    f.write("main/.git/worktrees/wt/gitdir", "../../../../wt/.git\n");
    assert!(f.detect().is_some());
    f.write("main/.git/worktrees/wt/gitdir", "../../../../other/.git\n");
    assert!(f.detect().is_none());
}

#[test]
fn a_pointer_through_a_symlink_resolves_to_the_real_main_directory() {
    let f = Fixture::new();
    std::os::unix::fs::symlink(f.root().join("main"), f.root().join("link")).unwrap();
    f.write("wt/.git", &format!("gitdir: {}\n", f.root().join("link/.git/worktrees/wt").display()));
    assert_eq!(f.detect().map(|(main, _)| main), Some(f.root().join("main/.git")));
}

#[test]
fn gitdir_detection_requires_head_objects_and_refs() {
    let f = Fixture::new();
    let g = f.root().join("main/.git");
    assert!(is_gitdir(&g));
    std::fs::remove_dir(g.join("refs")).unwrap();
    assert!(!is_gitdir(&g));
    assert!(!is_gitdir(&f.root().join("wt")));
}

/// 建立一個 git 目錄（只需有 HEAD、objects、refs）。
fn make_gitdir(path: PathBuf) {
    create_dir_all(path.join("objects")).unwrap();
    create_dir_all(path.join("refs")).unwrap();
    write(path.join("HEAD"), "ref: refs/heads/main\n").unwrap();
}

#[test]
fn scan_reports_nested_entries_without_following_links_or_entering_git() {
    let f = Fixture::new();
    create_dir_all(f.root().join("wt/inner/.git/sub/.git")).unwrap();
    create_dir_all(f.root().join("wt/deep/x")).unwrap();
    f.write("wt/deep/x/.git", "gitdir: nowhere\n");
    std::os::unix::fs::symlink(f.root().join("main"), f.root().join("wt/link")).unwrap();
    // 根目錄自己的 `.git`（wt/.git 檔）不列入；`.git` 內部與連結不掃描。
    assert_eq!(scan_nested(&f.root().join("wt")), vec![f.root().join("wt/deep/x/.git"), f.root().join("wt/inner/.git")]);
}

#[test]
fn module_dirs_recurse_into_nested_modules() {
    let f = Fixture::new();
    let modules = f.root().join("main/.git/modules");
    make_gitdir(modules.join("a/b"));
    make_gitdir(modules.join("a/b/modules/c"));
    create_dir_all(modules.join("empty")).unwrap();
    assert_eq!(module_dirs(&f.root().join("main/.git")), vec![modules.join("a/b"), modules.join("a/b/modules/c")]);
}

/// 審查第 1 點：`modules`、子模組自己的 `modules`，或 `modules` 本身是連結時，連結後的子樹不列出；同樣結構的真目錄則列出。
#[cfg(unix)]
#[test]
fn module_links_are_never_followed() {
    let f = Fixture::new();
    let outside = f.root().join("outside");
    make_gitdir(outside.join("proj"));
    let modules = f.root().join("main/.git/modules");
    // 1. 子模組的 modules 目錄是連結
    make_gitdir(modules.join("real"));
    create_dir_all(modules.join("real/modules")).unwrap();
    std::os::unix::fs::symlink(&outside, modules.join("real/modules/evil")).unwrap();
    // 對照組：同樣結構的真目錄
    make_gitdir(modules.join("control/modules/inner"));
    // 2. 子模組目錄本身是連結
    std::os::unix::fs::symlink(&outside, modules.join("linked")).unwrap();
    let listed = module_dirs(&f.root().join("main/.git"));
    assert_eq!(listed, vec![modules.join("control/modules/inner"), modules.join("real")]);
    // 3. modules 本身是連結
    std::fs::remove_dir_all(&modules).unwrap();
    std::os::unix::fs::symlink(&outside, &modules).unwrap();
    assert!(module_dirs(&f.root().join("main/.git")).is_empty());
}
