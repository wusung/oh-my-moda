use super::*;

fn repo() -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    git(dir.path(), &["init", "-q", "-b", "main"]);
    dir
}

fn git(dir: &Path, args: &[&str]) {
    assert!(Command::new("git").current_dir(dir).args(args).status().unwrap().success(), "{args:?}");
}

#[test]
fn trusted_folder_runs_plain_git() {
    let dir = repo();
    git(dir.path(), &["config", "filter.x.clean", "cat"]);
    for level in [TrustLevel::Parent, TrustLevel::Exact] {
        let cmd = command_at(level, dir.path(), &["status"]).unwrap();
        assert_eq!(cmd.get_args().collect::<Vec<_>>(), ["status"]);
    }
}

#[test]
fn untrusted_folder_overrides_programs() {
    let dir = repo();
    let cmd = command_at(TrustLevel::Untrusted, dir.path(), &["status", "--porcelain"]).unwrap();
    let args: Vec<_> = cmd.get_args().map(|a| a.to_string_lossy().into_owned()).collect();
    for needle in ["core.fsmonitor=false", "core.hooksPath=/dev/null", "--ignore-submodules=all"] {
        assert!(args.iter().any(|a| a == needle), "{needle}: {args:?}");
    }
}

#[test]
fn repo_programs_block_content_commands_only() {
    for (key, value) in [
        ("filter.x.clean", "cat"),
        ("filter.x.process", "cat"),
        ("diff.external", "cat"),
        ("diff.x.textconv", "cat"),
        ("merge.x.driver", "cat"),
    ] {
        let dir = repo();
        git(dir.path(), &["config", key, value]);
        for args in [&["status"][..], &["diff"], &["worktree", "add", "x"], &["show", "HEAD"], &["apply", "p"]] {
            assert_eq!(command_at(TrustLevel::Untrusted, dir.path(), args).err(), Some(RepoRunsPrograms), "{key} {args:?}");
        }
        for args in [&["rev-parse", "HEAD"][..], &["worktree", "list", "--porcelain"]] {
            assert!(command_at(TrustLevel::Untrusted, dir.path(), args).is_ok(), "{key} {args:?}");
        }
    }
    let dir = repo();
    git(dir.path(), &["config", "diff.x.xfuncname", "x"]);
    assert!(command_at(TrustLevel::Untrusted, dir.path(), &["diff"]).is_ok());
}

/// 不在 repo 內：由 git 自己回報，不當成危險設定。
#[test]
fn outside_a_repo_is_not_unsafe() {
    let dir = tempfile::tempdir().unwrap();
    assert!(!runs_programs(dir.path()));
}
