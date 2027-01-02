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
        // D-382：受信任時以 GIT_CONFIG_* 停用 fsmonitor 與 hook，argv 不加 `-c`。
        let envs: std::collections::BTreeMap<String, String> = cmd
            .get_envs()
            .map(|(k, v)| (k.to_string_lossy().to_string(), v.unwrap_or_default().to_string_lossy().to_string()))
            .collect();
        assert_eq!(envs.get("GIT_CONFIG_COUNT"), Some(&"2".to_string()));
        assert_eq!(
            envs.get("GIT_CONFIG_KEY_0"),
            Some(&"core.fsmonitor".to_string())
        );
        assert_eq!(envs.get("GIT_CONFIG_VALUE_0"), Some(&"false".to_string()));
        assert_eq!(envs.get("GIT_CONFIG_KEY_1"), Some(&"core.hooksPath".to_string()));
        assert_eq!(envs.get("GIT_CONFIG_VALUE_1"), Some(&"/dev/null".to_string()));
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
    // D-382、D-385：受信任時只停用 `core.fsmonitor` 與 hook，不改分頁器。
    let trusted = envs(TrustLevel::Exact);
    assert!(trusted.iter().any(|k| k == "GIT_CONFIG_COUNT") && !trusted.iter().any(|k| k == "GIT_PAGER"), "{trusted:?}");
}

/// D-385：設定式 hook 逐一停用，受信任時以 GIT_CONFIG_* 傳入；名稱含空白、`.`、`=` 照原樣傳遞。
#[test]
fn config_hooks_are_disabled() {
    let dir = repo();
    for name in ["a b", "x.y", "k=v"] {
        git(dir.path(), &["config", &format!("hook.{name}.command"), "true"]);
    }
    // 受信任：GIT_CONFIG_* 傳入，argv 保持 `git <子命令> …`。
    let cmd = command_at(TrustLevel::Exact, dir.path(), &["update-ref", "refs/heads/n", "HEAD"]).unwrap();
    let envs: std::collections::BTreeMap<String, String> = cmd
        .get_envs()
        .map(|(k, v)| (k.to_string_lossy().to_string(), v.unwrap_or_default().to_string_lossy().to_string()))
        .collect();
    assert_eq!(envs.get("GIT_CONFIG_COUNT"), Some(&"5".to_string()));
    assert_eq!(
        envs.iter().filter_map(|(k, v)| k.strip_prefix("GIT_CONFIG_KEY_").map(|_| v.as_str())).collect::<Vec<_>>(),
        ["core.fsmonitor", "core.hooksPath", "hook.a b.enabled", "hook.k=v.enabled", "hook.x.y.enabled"]
    );
    assert_eq!(
        envs.iter().filter_map(|(k, v)| k.strip_prefix("GIT_CONFIG_VALUE_").map(|_| v.as_str())).collect::<Vec<_>>(),
        ["false", "/dev/null", "false", "false", "false"]
    );
    assert_eq!(cmd.get_args().collect::<Vec<_>>(), ["update-ref", "refs/heads/n", "HEAD"]);
    // 未信任：維持以 -c 放在子命令之前。
    let cmd = command_at(TrustLevel::Untrusted, dir.path(), &["update-ref", "refs/heads/n", "HEAD"]).unwrap();
    let all: Vec<_> = cmd.get_args().map(|a| a.to_str().unwrap()).collect();
    let at = |needle: &str| all.iter().position(|a| *a == needle).unwrap_or_else(|| panic!("{needle}: {all:?}"));
    for needle in ["hook.a b.enabled=false", "hook.x.y.enabled=false", "--config-env=hook.k=v.enabled=OMMD_GIT_FALSE"] {
        assert!(at(needle) < at("update-ref"), "{all:?}");
    }
}

/// 使用者原本的 `GIT_CONFIG_*`（0、1）保留不動，我們的覆寫接在後面。
#[test]
fn tool_overrides_follow_the_inherited_config() {
    assert_eq!(inherited_count(Some("2".into())), 2);
    assert_eq!((inherited_count(None), inherited_count(Some("x".into()))), (0, 0));
    let dir = repo();
    git(dir.path(), &["config", "hook.h.command", "true"]);
    let mut cmd = Command::new("gh");
    cmd.current_dir(dir.path());
    append_tool_config(&mut cmd, 2, &ALWAYS);
    let envs: std::collections::BTreeMap<_, _> = cmd
        .get_envs()
        .map(|(k, v)| (k.to_str().unwrap().to_string(), v.unwrap().to_str().unwrap().to_string()))
        .collect();
    let expected = [
        ("GIT_CONFIG_COUNT", "5"),
        ("GIT_CONFIG_KEY_2", "core.fsmonitor"),
        ("GIT_CONFIG_VALUE_2", "false"),
        ("GIT_CONFIG_KEY_3", "core.hooksPath"),
        ("GIT_CONFIG_VALUE_3", "/dev/null"),
        ("GIT_CONFIG_KEY_4", "hook.h.enabled"),
        ("GIT_CONFIG_VALUE_4", "false"),
    ];
    assert_eq!(envs, expected.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect());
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

/// `submodule.<name>.ignore=none` 不能蓋過 `--ignore-submodules`：未信任時 diff
/// 仍須帶指標遮蔽參數，呼叫端的 `--` 之後的參數不受影響。
#[test]
fn submodule_ignore_none_does_not_override_pointers() {
    let dir = repo();
    git(dir.path(), &["config", "submodule.x.ignore", "none"]);
    let cmd = command_at(TrustLevel::Untrusted, dir.path(), &["diff", "HEAD", "--", "p"]).unwrap();
    let all: Vec<_> = cmd.get_args().map(|a| a.to_str().unwrap()).collect();
    assert!(
        all.windows(2).any(|w| w == ["--ignore-submodules=dirty", "--submodule=short"]),
        "{all:?}"
    );
    assert!(all.contains(&"--"), "{all:?}");
    assert!(all.contains(&"p"), "{all:?}");
}

/// 未信任時的 diff 仍保留 submodule 指標變更（不進入 submodule 內部）。
#[test]
fn untrusted_diff_still_shows_submodule_pointer_changes() {
    let dir = repo();
    // 建立一個 submodule：先 init 一個子 repo，再加入
    let sub = tempfile::tempdir().unwrap();
    git(sub.path(), &["init", "-q", "-b", "main"]);
    git(sub.path(), &["config", "user.name", "t"]);
    git(sub.path(), &["config", "user.email", "t@example.invalid"]);
    std::fs::write(sub.path().join("s.txt"), "s\n").unwrap();
    git(sub.path(), &["add", "s.txt"]);
    git(sub.path(), &["commit", "-q", "-m", "sub init"]);

    // Git 預設不允許 file 協定，須先顯式允許才能以本機路徑建立 submodule。
    unsafe { std::env::set_var("GIT_ALLOW_PROTOCOL", "file") };

    git(dir.path(), &["submodule", "add", sub.path().to_str().unwrap(), "sub"]);
    // 父 repo commit 需身分識別，CI 執行環境未必設定全域 identity。
    git(dir.path(), &["config", "user.name", "t"]);
    git(dir.path(), &["config", "user.email", "t@example.invalid"]);
    git(dir.path(), &["commit", "-q", "-m", "add submodule"]);

    // 指標變更：在 submodule 內新增 commit，再更新父 repo 的指標
    std::fs::write(sub.path().join("s2.txt"), "s2\n").unwrap();
    git(sub.path(), &["add", "s2.txt"]);
    git(sub.path(), &["commit", "-q", "-m", "sub change"]);
    git(dir.path(), &["add", "sub"]);
    // 不 commit，保留 staged 的指標變更

    let cmd = command_at(TrustLevel::Untrusted, dir.path(), &["diff", "--cached"]).unwrap();
    let all: Vec<_> = cmd.get_args().map(|a| a.to_str().unwrap()).collect();
    let joined = all.join(" ");
    // 必須帶 --ignore-submodules=dirty --submodule=short
    assert!(
        joined.contains("--ignore-submodules=dirty") && joined.contains("--submodule=short"),
        "{all:?}"
    );
}

/// 矩陣測試：每個 git 命令 × 各種 repo 設定，未信任時都不執行會跑程式的設定。
#[test]
fn d114_git_matrix() {
    let commands_and_keys: [(&[&str], &str, &str); 8] = [
        // (子命令參數, 設定鍵, 設定值)
        (&["diff"], "filter.x.clean", "cat"),
        (&["diff"], "filter.x.smudge", "cat"),
        (&["diff"], "filter.x.process", "cat"),
        (&["diff"], "diff.external", "cat"),
        (&["diff"], "diff.x.textconv", "cat"),
        (&["diff"], "diff.x.command", "cat"),
        (&["show"], "gpg.program", "cat"),
        (&["show"], "gpg.ssh.program", "cat"),
    ];

    for (cmd_args, key, value) in commands_and_keys {
        let dir = repo();
        git(dir.path(), &["config", key, value]);
        assert!(
            command_at(TrustLevel::Untrusted, dir.path(), cmd_args).is_err(),
            "{key} {cmd_args:?} 應被拒絕"
        );
        // 已信任時照常執行
        assert!(
            command_at(TrustLevel::Exact, dir.path(), cmd_args).is_ok(),
            "{key} {cmd_args:?} 已信任時應執行"
        );
        // 只信任上層時也不受影響（非 git repo 內的設定不會被檢查）
        assert!(
            command_at(TrustLevel::Parent, dir.path(), cmd_args).is_ok(),
            "{key} {cmd_args:?} Parent 層應執行"
        );
    }

    // pager：未信任時 `git diff` 不應啟動 pager（呼叫端的 `restrict` 已加 --no-pager）。
    let dir = repo();
    git(dir.path(), &["config", "pager.worktree", "cat"]);
    let cmd = command_at(TrustLevel::Untrusted, dir.path(), &["diff"]).unwrap();
    let all: Vec<_> = cmd.get_args().map(|a| a.to_str().unwrap()).collect();
    assert!(all.contains(&"--no-pager"), "{all:?}");

    // submodule 指標變更仍出現在 diff 中（不進入 submodule 內部）。
    let dir2 = repo();
    git(dir2.path(), &["config", "diff.submodule", "diff"]);
    let cmd2 = command_at(TrustLevel::Untrusted, dir2.path(), &["diff"]).unwrap();
    let all2: Vec<_> = cmd2.get_args().map(|a| a.to_str().unwrap()).collect();
    assert!(
        all2.contains(&"--ignore-submodules=dirty")
            && all2.contains(&"--submodule=short"),
        "{all2:?}"
    );
}
