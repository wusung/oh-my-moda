use super::*;

use std::fs;
use std::process::Command;

/// Init a temp git repo with one commit on the default branch.
fn git_repo_with_commit() -> tempfile::TempDir {
    let dir = tempfile::tempdir().expect("create temp dir");
    let git = |args: &[&str]| {
        Command::new("git")
            .current_dir(dir.path())
            .args(args)
            .output()
            .expect("git command must run")
    };
    git(&["init", "-q"]);
    git(&["config", "user.email", "ommd-test@example.com"]);
    git(&["config", "user.name", "ommd test"]);
    fs::write(dir.path().join("README.md"), "hello\n").unwrap();
    git(&["add", "README.md"]);
    git(&["commit", "-q", "-m", "initial"]);
    dir
}

#[test]
fn capture_reports_cwd_platform_date() {
    let info = capture_environment();
    assert_eq!(
        info.cwd,
        std::env::current_dir()
            .ok()
            .map(|p| p.to_string_lossy().into_owned())
    );
    let arch = std::env::consts::ARCH;
    assert!(
        info.platform
            .as_deref()
            .is_some_and(|p| p.contains(arch)),
        "platform must contain the machine arch, got {:?}",
        info.platform
    );
    let today = chrono::Local::now().format("%Y-%m-%d").to_string();
    assert_eq!(info.date.as_deref(), Some(today.as_str()));
}

/// D-284：子代理單元進入另一個 worktree 後，環境區塊的 cwd／branch／dirty 指向該 worktree，而非行程目錄。
#[tokio::test]
async fn capture_follows_execution_unit_directory() {
    let process = std::env::current_dir().unwrap();
    let other = git_repo_with_commit();
    Command::new("git")
        .current_dir(other.path())
        .args(["checkout", "-q", "-b", "ommd-unit-branch"])
        .output()
        .expect("git checkout must run");
    fs::write(other.path().join("dirty.txt"), "x\n").unwrap();
    let unit_dir = other.path().to_path_buf();
    crate::exec_cwd::scope(async {
        crate::exec_cwd::set(&unit_dir);
        let info = capture_environment();
        assert_eq!(info.cwd.as_deref(), unit_dir.to_str());
        assert_eq!(info.git_branch.as_deref(), Some("ommd-unit-branch"));
        assert_eq!(info.git_dirty, Some(true));
    })
    .await;
    assert_eq!(std::env::current_dir().unwrap(), process, "行程目錄不變");
}

#[test]
fn git_branch_in_temp_repo() {
    let dir = git_repo_with_commit();
    let out = Command::new("git")
        .current_dir(dir.path())
        .args(["checkout", "-q", "-b", "ommd-env-test"])
        .output()
        .expect("git checkout must run");
    assert!(out.status.success(), "git checkout -b failed");
    assert_eq!(git_branch(dir.path()).as_deref(), Some("ommd-env-test"));
}

#[test]
fn git_dirty_tracks_uncommitted_changes() {
    let dir = git_repo_with_commit();
    assert_eq!(git_dirty(dir.path()), Some(false));
    fs::write(dir.path().join("untracked.txt"), "x\n").unwrap();
    assert_eq!(git_dirty(dir.path()), Some(true));
}

#[test]
fn git_fields_none_outside_repo() {
    let dir = tempfile::tempdir().expect("create temp dir");
    assert_eq!(git_branch(dir.path()), None);
    assert_eq!(git_dirty(dir.path()), None);
}

#[test]
fn render_includes_all_fields() {
    let info = EnvironmentInfo {
        cwd: Some("/home/ubuntu/proj".to_string()),
        platform: Some("Linux x86_64".to_string()),
        date: Some("2026-12-14".to_string()),
        git_branch: Some("main".to_string()),
        git_dirty: Some(true),
    };
    let out = render(&info);
    for token in [
        "## Environment (REQ-238)",
        "- cwd: /home/ubuntu/proj",
        "- platform: Linux x86_64",
        "- date: 2026-12-14",
        "- git: branch main (dirty)",
    ] {
        assert!(out.contains(token), "missing {token:?} in:\n{out}");
    }
}

#[test]
fn render_reports_clean_git() {
    let info = EnvironmentInfo {
        cwd: Some("/home/ubuntu/proj".to_string()),
        platform: Some("Linux x86_64".to_string()),
        date: Some("2026-12-14".to_string()),
        git_branch: Some("main".to_string()),
        git_dirty: Some(false),
    };
    assert!(render(&info).contains("- git: branch main (clean)"));
}

#[test]
fn render_omits_git_outside_repo() {
    let info = EnvironmentInfo {
        cwd: Some("/home/ubuntu/proj".to_string()),
        platform: Some("Linux x86_64".to_string()),
        date: Some("2026-12-14".to_string()),
        git_branch: None,
        git_dirty: None,
    };
    let out = render(&info);
    assert!(!out.contains("git:"));
    assert!(out.contains("- cwd: /home/ubuntu/proj"));
}

#[test]
fn render_empty_for_default_info() {
    assert_eq!(render(&EnvironmentInfo::default()), "");
}
