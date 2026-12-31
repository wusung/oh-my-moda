//! D-385：ommd 自行執行的 git 不執行 repo 的 hook，受信任的資料夾亦同。
//! 探針只建立標記檔，不記錄任何環境變數值。

use crate::d114_support::*;

const HOOKS: [&str; 3] = ["post-checkout", "post-index-change", "reference-transaction"];

/// hook 的三種放法：(名稱, hook 所在目錄（相對 `proj`）, `core.hooksPath` 的值)。
#[derive(Clone, Copy, Debug)]
enum Place {
    DotGit,
    Absolute,
    Relative,
}

const PLACES: [Place; 3] = [Place::DotGit, Place::Absolute, Place::Relative];

/// 受信任的 repo，三種 hook 都會建立同名標記檔。
fn hooked_repo(place: Place) -> Sandbox {
    let mut sb = Sandbox::new();
    sb.repo("proj");
    sb.cwd("proj");
    sb.trust(&["proj"]);
    let dir = match place {
        Place::DotGit => "proj/.git/hooks",
        Place::Absolute | Place::Relative => "proj/githooks",
    };
    for hook in HOOKS {
        let body = format!("#!/bin/sh\n{}\n", sb.touch(hook));
        sb.write(&format!("{dir}/{hook}"), &body);
        let mode = std::os::unix::fs::PermissionsExt::from_mode(0o755);
        std::fs::set_permissions(sb.path(dir).join(hook), mode).unwrap();
    }
    match place {
        Place::DotGit => {}
        Place::Absolute => {
            let path = sb.path(dir);
            sb.git("proj", &["config", "core.hooksPath", path.to_str().unwrap()]);
        }
        // 相對路徑以 worktree 根目錄解析，hook 要進版控才會出現在新的 worktree。
        Place::Relative => {
            sb.git("proj", &["add", "githooks"]);
            sb.git("proj", &["commit", "-q", "-m", "hooks"]);
            sb.git("proj", &["config", "core.hooksPath", "githooks"]);
        }
    }
    // 讓 index 的 stat 過期，`git status` 才會重寫 index。
    sb.write("proj/a.txt", "one\n");
    sb.clear_marks();
    sb
}

fn plain_git(sb: &Sandbox, args: &[&str]) {
    let out = std::process::Command::new("git")
        .current_dir(sb.path("proj"))
        .env("HOME", sb.path("home"))
        .args(args)
        .output()
        .unwrap();
    assert!(out.status.success(), "{args:?}: {}", String::from_utf8_lossy(&out.stderr));
}

/// 對照：手動 `git worktree add` 三種 hook 都有執行。
#[test]
fn d385_manual_worktree_add_runs_the_hooks() {
    for place in PLACES {
        let sb = hooked_repo(place);
        plain_git(&sb, &["worktree", "add", "-q", "-b", "manual", "../manual"]);
        assert_eq!(sb.marks(), HOOKS, "{place:?}");
    }
}

#[test]
fn d385_trusted_print_runs_no_hooks() {
    for place in PLACES {
        let sb = hooked_repo(place);
        let run = sb.run(&["-p", "hi"]);
        assert_eq!(run.code, Some(0), "{place:?} {}{}", run.stdout, run.stderr);
        assert_eq!(sb.marks(), Vec::<String>::new(), "{place:?} {}", run.stderr);
        // 對照：同一個 repo 手動 `git status` 會觸發。
        sb.write("proj/a.txt", "one\n");
        plain_git(&sb, &["status", "--porcelain"]);
        assert!(sb.marks().iter().any(|m| m == "post-index-change"), "{place:?} {:?}", sb.marks());
    }
}

#[test]
fn d385_trusted_worktree_is_created_without_hooks() {
    for place in PLACES {
        let sb = hooked_repo(place);
        let run = sb.run(&["-p", "hi", "--worktree", "one"]);
        assert!(sb.path("proj/.ommd-worktrees/one/a.txt").exists(), "{place:?} {}{}", run.stdout, run.stderr);
        assert_eq!(sb.marks(), Vec::<String>::new(), "{place:?} {}", run.stderr);
    }
}

/// 模型用 Bash 執行的 `git commit` 照常執行 hook。
#[test]
fn d385_bash_tool_commit_still_runs_hooks() {
    let sb = hooked_repo(Place::DotGit);
    let commit = "git -c user.name=t -c user.email=t@example.invalid commit -q --allow-empty -m x";
    let prompt = format!("{RUN_BASH}{commit};");
    let run = sb.run(&["--allowed-tools", "Bash", "-p", &prompt]);
    assert!(sb.marks().iter().any(|m| m == "reference-transaction"), "{}{}", run.stdout, run.stderr);
}
