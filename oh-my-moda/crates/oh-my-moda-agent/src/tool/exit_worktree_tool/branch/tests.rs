use super::*;
use crate::tool::worktree_access::state::Entry;
use std::process::Command;

fn state(worktree: &str, branch: Option<&str>) -> WorktreeState {
    WorktreeState {
        common_dir: "/r/.git".into(),
        worktree: worktree.into(),
        original_dir: "/r".into(),
        entry: Entry::Created,
        branch: branch.map(Into::into),
        base: None,
    }
}

#[test]
fn branch_comes_from_the_state_or_the_naming_rule() {
    for (worktree, recorded, expected) in [
        ("/r/.claude/worktrees/worktree-n1", Some("other"), Some("other")),
        ("/r/.claude/worktrees/worktree-n1", None, Some("worktree-n1")),
        ("/r/.claude/worktrees/worktree-a/b", None, Some("worktree-a/b")),
        ("/r/.ommd-worktrees/side", None, Some("side")),
        ("/r/.ommd-worktrees/side/.claude/worktrees/worktree-n1", None, Some("worktree-n1")),
        ("/r/elsewhere", None, None),
    ] {
        assert_eq!(created(&state(worktree, recorded)).as_deref(), expected, "{worktree}");
    }
}

/// 不在 ommd 建立的分支上時，不執行 git。
#[test]
fn other_branches_are_never_deleted() {
    let nowhere = Path::new("/nonexistent");
    for (created, current) in [(Some("w"), Some("mine")), (Some("w"), None), (None, Some("mine"))] {
        assert!(delete(nowhere, nowhere, created, current, Some("c")).unwrap_err().starts_with("no branch was deleted"));
    }
}

fn git(dir: &Path, args: &[&str]) -> String {
    let identity = ["-c", "user.name=t", "-c", "user.email=t@example.invalid"];
    let out = Command::new("git").current_dir(dir).args(identity).args(args).output().unwrap();
    assert!(out.status.success(), "git {args:?}：{}", String::from_utf8_lossy(&out.stderr));
    String::from_utf8(out.stdout).unwrap().trim_end().to_string()
}

/// 庫 `r` 有分支 `w`、`w.x`；worktree `d` 在分支 `other` 上。
fn repo(root: &Path) -> (PathBuf, PathBuf) {
    let (main, linked) = (root.join("r"), root.join("d"));
    fs::create_dir(&main).unwrap();
    git(&main, &["init", "-q", "-b", "main"]);
    git(&main, &["commit", "-q", "--allow-empty", "-m", "init"]);
    git(&main, &["branch", "w"]);
    git(&main, &["branch", "w.x"]);
    git(&main, &["worktree", "add", "-q", "-b", "other", linked.to_str().unwrap()]);
    (main, linked)
}

fn delete_w(main: &Path, commit: Option<&str>) -> Result<String, String> {
    delete(main, &main.join(".git"), Some("w"), Some("w"), commit)
}

/// 分支與它的設定區段一起刪除，名稱相近的分支不受影響。
#[test]
fn branch_and_its_settings_are_deleted() {
    let dir = tempfile::tempdir().unwrap();
    let (main, _) = repo(dir.path());
    let commit = git(&main, &["rev-parse", "w"]);
    for key in ["branch.w.remote", "branch.w.merge", "branch.w.x.remote"] {
        git(&main, &["config", key, "v"]);
    }
    assert!(delete_w(&main, None).unwrap_err().starts_with("kept branch w (its commit could not be read)"));
    assert!(delete_w(&main, Some(&"1".repeat(40))).unwrap_err().starts_with("kept branch w ("));
    assert_eq!(delete_w(&main, Some(&commit)).unwrap(), "deleted branch w");
    assert_eq!(git(&main, &["for-each-ref", "--format=%(refname:short)", "refs/heads"]), "main\nother\nw.x");
    assert_eq!(git(&main, &["config", "--local", "--name-only", "--get-regexp", "^branch"]), "branch.w.x.remote");
}

/// rebase 或 bisect 進行中時，HEAD 不在分支上，git 仍視為使用中。
#[test]
fn branch_in_a_rebase_or_bisect_is_kept() {
    for bisect in [false, true] {
        let dir = tempfile::tempdir().unwrap();
        let (main, linked) = repo(dir.path());
        let commit = git(&main, &["rev-parse", "w"]);
        git(&linked, &["switch", "-q", "w"]);
        assert!(delete_w(&main, Some(&commit)).unwrap_err().contains("used by the worktree at"));
        if bisect {
            git(&linked, &["bisect", "start"]);
            git(&linked, &["switch", "-q", "--detach"]);
        } else {
            git(&linked, &["-c", "sequence.editor=echo break >", "rebase", "-q", "-i", "HEAD"]);
        }
        let reason = delete_w(&main, Some(&commit)).unwrap_err();
        assert!(reason.contains("rebase or bisect in progress"), "{reason}");
        let refused = Command::new("git").current_dir(&main).args(["branch", "-D", "w"]).output().unwrap();
        assert!(!refused.status.success(), "對照：git 也拒絕");
        git(&linked, &[if bisect { "bisect" } else { "rebase" }, if bisect { "reset" } else { "--abort" }]);
        git(&linked, &["switch", "-q", "other"]);
        delete_w(&main, Some(&commit)).unwrap();
    }
}
