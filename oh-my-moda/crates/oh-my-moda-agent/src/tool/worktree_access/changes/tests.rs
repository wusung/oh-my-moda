use super::*;
use crate::tool::worktree_access::state::Entry;
use std::process::Command;

fn run(dir: &Path, args: &[&str]) {
    let out = Command::new("git")
        .current_dir(dir)
        .args(["-c", "user.name=t", "-c", "user.email=t@example.invalid"])
        .args(args)
        .output()
        .unwrap();
    assert!(out.status.success(), "git {args:?}：{}", String::from_utf8_lossy(&out.stderr));
}

/// 庫 `r` 與它的 worktree `w`（分支 `w`，沒有變更）。
fn repo(root: &Path) -> WorktreeState {
    let (main, worktree) = (root.join("r"), root.join("w"));
    std::fs::create_dir(&main).unwrap();
    run(&main, &["init", "-q", "-b", "main"]);
    run(&main, &["commit", "-q", "--allow-empty", "-m", "init"]);
    run(&main, &["worktree", "add", "-q", "-b", "w", worktree.to_str().unwrap()]);
    WorktreeState {
        common_dir: main.join(".git"),
        base: head_commit(&main),
        worktree,
        original_dir: main,
        entry: Entry::Created,
        branch: Some("w".into()),
    }
}

#[test]
fn every_kind_of_change_is_reported() {
    let dir = tempfile::tempdir().unwrap();
    let state = repo(dir.path());
    let loss = || Changes::inspect(&state, &state.original_dir).loss();
    assert_eq!(loss(), None);

    std::fs::write(state.worktree.join("one"), "").unwrap();
    let one = loss().unwrap();
    assert_eq!(one.text, "The worktree has 1 uncommitted file. Removing it will discard this work permanently.");
    std::fs::rename(state.worktree.join("one"), state.worktree.join("two")).unwrap();
    let two = loss().unwrap();
    assert!(one.text == two.text && one != two, "數量相同，但不是同一份損失");

    run(&state.worktree, &["commit", "-q", "--allow-empty", "-m", "a"]);
    run(&state.worktree, &["commit", "-q", "--allow-empty", "-m", "b"]);
    assert!(loss().unwrap().text.contains("1 uncommitted file, 2 commits not on the original branch."));
}

/// 沒有基礎、基礎無效，或原目錄已不存在：以能確認的部分判斷，都不能確認時視為有變更。
#[test]
fn unusable_records_never_hide_commits() {
    let dir = tempfile::tempdir().unwrap();
    let mut state = repo(dir.path());
    let main = state.original_dir.clone();
    let gone = dir.path().join("gone");
    let known = state.base.clone();
    for base in [known, None, Some("--all".into())] {
        state.base = base;
        state.original_dir = gone.clone();
        assert_eq!(Changes::inspect(&state, &main).loss(), None, "{:?}", state.base);
    }
    let unknown = Changes::inspect(&state, &gone).loss().unwrap();
    assert!(unknown.text.contains("could not be checked (the original branch could not be found)"), "{}", unknown.text);
    state.base = Some("0".repeat(40));
    let unknown = Changes::inspect(&state, &main).loss().unwrap();
    assert!(unknown.text.contains("could not be checked (git rev-list failed"), "{}", unknown.text);

    run(&state.worktree, &["commit", "-q", "--allow-empty", "-m", "a"]);
    state.base = None;
    assert!(Changes::inspect(&state, &main).loss().unwrap().text.contains("1 commit"));
}
