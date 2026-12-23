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
    for needle in ["--no-pager", "core.fsmonitor=false", "core.hooksPath=/dev/null", "--ignore-submodules=all"] {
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
        ("includeIf.gitdir:**/worktrees/**.path", "extra.cfg"),
        ("includeIf.onbranch:x.path", "extra.cfg"),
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

#[test]
fn external_tools_get_the_same_overrides() {
    let envs = |level| {
        let mut cmd = Command::new("gh");
        restrict_tool_at(level, &mut cmd);
        cmd.get_envs().map(|(k, _)| k.to_string_lossy().into_owned()).collect::<Vec<_>>()
    };
    let untrusted = envs(TrustLevel::Untrusted);
    for key in ["GIT_PAGER", "GIT_CONFIG_COUNT", "GIT_CONFIG_KEY_0"] {
        assert!(untrusted.iter().any(|k| k == key), "{key}: {untrusted:?}");
    }
    assert!(envs(TrustLevel::Exact).is_empty());
}

/// 不在 repo 內：由 git 自己回報，不當成危險設定。
#[test]
fn outside_a_repo_is_not_unsafe() {
    let dir = tempfile::tempdir().unwrap();
    assert!(!runs_programs(dir.path(), ""));
}

/// 參數緊接在子命令之後：呼叫端的參數可能含 `--`。
#[test]
fn untrusted_diff_stays_out_of_submodules() {
    let dir = repo();
    for (args, expected) in [
        (&["diff", "a", "--", "p"][..], &["diff", "--ignore-submodules=dirty", "--submodule=short", "a", "--", "p"][..]),
        (&["show", "a:p"], &["show", "--ignore-submodules=dirty", "--submodule=short", "a:p"]),
        (&["status", "--porcelain"], &["status", "--ignore-submodules=all", "--porcelain"]),
        (&["apply", "p"], &["apply", "p"]),
    ] {
        let cmd = command_at(TrustLevel::Untrusted, dir.path(), args).unwrap();
        let all: Vec<_> = cmd.get_args().map(|a| a.to_str().unwrap()).collect();
        assert!(all.ends_with(expected), "{all:?}");
    }
}

/// 只影響單一子命令的設定，不連帶略過其他命令。
#[test]
fn keys_that_matter_to_one_command_only() {
    for (key, value, blocked) in [
        ("gpg.program", "cat", &["show", "HEAD:p"][..]),
        ("gpg.ssh.program", "cat", &["show", "HEAD:p"]),
        ("extensions.worktreeConfig", "true", &["worktree", "remove", "x"]),
    ] {
        let dir = repo();
        git(dir.path(), &["config", key, value]);
        assert!(command_at(TrustLevel::Untrusted, dir.path(), blocked).is_err(), "{key}");
        for args in [&["diff"][..], &["status"], &["worktree", "add", "x"]] {
            assert!(command_at(TrustLevel::Untrusted, dir.path(), args).is_ok(), "{key} {args:?}");
        }
    }
}

/// 沒有確認過的子命令不執行。
#[test]
fn unknown_subcommands_are_refused() {
    let dir = repo();
    assert!(command_at(TrustLevel::Untrusted, dir.path(), &["submodule", "update"]).is_err());
    assert!(command_at(TrustLevel::Exact, dir.path(), &["submodule", "update"]).is_ok());
}
