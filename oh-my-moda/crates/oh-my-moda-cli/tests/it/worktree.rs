use assert_cmd::Command;
use predicates::prelude::*;
use std::path::Path;
use std::process::Command as StdCommand;
use crate::common;

fn init_repo() -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    let run = |args: &[&str]| {
        let status = StdCommand::new("git")
            .arg("-C")
            .arg(dir.path())
            .args(args)
            .status()
            .unwrap();
        assert!(status.success(), "git {:?} failed", args);
    };
    run(&["init", "-b", "main"]);
    run(&["config", "user.email", "ommd-test@example.com"]);
    run(&["config", "user.name", "ommd-test"]);
    std::fs::write(dir.path().join("README.md"), "test repo\n").unwrap();
    run(&["add", "."]);
    run(&["commit", "-m", "init"]);
    dir
}

fn omd_in(dir: &Path) -> Command {
    let mut cmd = Command::cargo_bin("ommd").unwrap();
    cmd.current_dir(dir);
    common::with_mock_env(&mut cmd);
    cmd.env("OMMD_MODEL", "moda");
    cmd
}

fn worktree_list(repo: &Path) -> String {
    let out = StdCommand::new("git")
        .arg("-C")
        .arg(repo)
        .args(["worktree", "list"])
        .output()
        .unwrap();
    String::from_utf8_lossy(&out.stdout).into_owned()
}

// AC-055-01: `ommd --worktree myworktree --print "test"` creates a worktree named
// "myworktree" and runs the command.
#[test]
fn ac_055_01_named_worktree_is_created_and_command_runs() {
    let repo = init_repo();

    omd_in(repo.path())
        .args(["--worktree", "myworktree", "--print", "test"])
        .assert()
        .success()
        .stdout(predicate::str::contains("test"));

    let wt = repo.path().join(".ommd-worktrees/myworktree");
    assert!(wt.is_dir(), "worktree directory should exist at {:?}", wt);
    assert!(
        wt.join("README.md").exists(),
        "worktree should contain the checkout"
    );
}

// AC-055-02: `ommd -w --print "test"` auto-generates a name and creates the worktree.
#[test]
fn ac_055_02_unnamed_worktree_is_auto_named() {
    let repo = init_repo();

    omd_in(repo.path())
        .args(["-w", "--print", "test"])
        .assert()
        .success()
        .stdout(predicate::str::contains("test"));

    let wt_root = repo.path().join(".ommd-worktrees");
    let entries: Vec<_> = std::fs::read_dir(&wt_root)
        .unwrap_or_else(|e| {
            panic!(
                "auto-named worktree dir should exist at {:?}: {}",
                wt_root, e
            )
        })
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    assert_eq!(
        entries.len(),
        1,
        "expected exactly one auto-named worktree, got {:?}",
        entries
    );
    assert!(
        entries[0].starts_with("ommd-"),
        "auto-generated name should start with 'ommd-', got {:?}",
        entries[0]
    );
}

// AC-055-03: `git worktree list` shows the newly created worktree.
#[test]
fn ac_055_03_worktree_visible_in_git_worktree_list() {
    let repo = init_repo();

    omd_in(repo.path())
        .args(["--worktree", "listed", "--print", "test"])
        .assert()
        .success();

    let list = worktree_list(repo.path());
    assert!(
        list.contains(".ommd-worktrees/listed"),
        "git worktree list should include the new worktree:\n{}",
        list
    );
}

// AC-055-04: basic file operations work inside the new worktree.
#[test]
fn ac_055_04_basic_operations_work_inside_worktree() {
    let repo = init_repo();

    omd_in(repo.path())
        .args(["--worktree", "basiccheck", "--print", "test"])
        .assert()
        .success();

    let wt = repo.path().join(".ommd-worktrees/basiccheck");

    // Read the checked-out file.
    let content = std::fs::read_to_string(wt.join("README.md")).unwrap();
    assert_eq!(content, "test repo\n");

    // git works inside the worktree.
    let out = StdCommand::new("git")
        .arg("-C")
        .arg(&wt)
        .args(["status", "--porcelain"])
        .output()
        .unwrap();
    assert!(out.status.success());

    // The binary itself runs with cwd inside the worktree.
    omd_in(&wt)
        .args(["--print", "inside"])
        .assert()
        .success()
        .stdout(predicate::str::contains("inside"));
}

// NFR-055-02: outside a git repository, a clear error is given and the command fails.
#[test]
fn nfr_055_02_non_git_directory_fails_with_clear_error() {
    let dir = tempfile::tempdir().unwrap();

    omd_in(dir.path())
        .args(["--worktree", "foo", "--print", "test"])
        .assert()
        .failure()
        .stderr(predicate::str::contains("git"));
}
