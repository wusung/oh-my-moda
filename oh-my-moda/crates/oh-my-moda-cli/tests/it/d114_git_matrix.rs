//! D-114（FR-293-11）：ommd 執行的每個 git 命令 × 每種會執行程式的設定 ×（外層 repo、submodule）。
//!
//! 未信任時不得留下任何標記檔。命令都接上 PTY，讓 pager 也有機會啟動；對照組是不加防護的同一個命令。
//! `cargo test --test d114_git_matrix -- --nocapture` 會印出結果表。
#![cfg(unix)]

use crate::d114_support::pty::Pty;
use crate::d114_support::submodule::*;
use crate::d114_support::*;
use oh_my_moda_agent::repo_git;
use oh_my_moda_config::trust::{self, TrustLevel};
use std::process::Command;
use crate::d114_support;

/// (名稱, 執行的資料夾, 參數)；`{n}` 換成不重複的名稱。參數與各呼叫點相同。
const COMMANDS: &[(&str, &str, &[&str])] = &[
    ("diff <commit>", "proj", &["diff", "--no-color", "--no-ext-diff", "main"]),
    ("diff <a> <b> -- <path>", "proj", &["diff", "--no-color", "--no-ext-diff", "main", "HEAD", "--", "."]),
    ("diff --no-index", "proj", &["diff", "--no-color", "--no-index", "--", "/dev/null", "new.txt"]),
    ("cat-file -e", "proj", &["cat-file", "-e", "main:a.txt"]),
    ("show <rev>:<file>", "proj", &["show", "main:a.txt"]),
    ("show <rev>:<gitlink>", "proj", &["show", "rules:REVIEW.md"]),
    ("apply", "proj", &["apply", "--recount", "--whitespace=nowarn", "../fix.patch"]),
    ("status", "proj", &["status", "--porcelain"]),
    ("worktree add", "proj", &["worktree", "add", "-b", "{n}", "../{n}"]),
    ("worktree add <base>", "proj", &["worktree", "add", "-b", "{n}", "../{n}", "HEAD~1"]),
    ("worktree remove", "proj", &["worktree", "remove", "../linked"]),
    ("worktree remove (submodule)", "proj", &["worktree", "remove", "../linked-sub"]),
    // `worktree.baseRef` 與 `/code-review` 共用的預設分支解析（D-152 `base_ref.rs`、`target::default_base`）
    ("symbolic-ref", "proj", &["symbolic-ref", "--quiet", "refs/remotes/origin/HEAD"]),
    ("rev-parse <rev>^{commit}", "proj", &["rev-parse", "--verify", "--quiet", "HEAD^{commit}"]),
    ("rev-parse --absolute-git-dir", "proj", &["rev-parse", "--absolute-git-dir"]),
    // `ExitWorktree` 刪除分支（D-249）；以建立代替刪除，兩者都會觸發 reference-transaction hook
    ("for-each-ref", "proj", &["for-each-ref", "--format=%(worktreepath)", "refs/heads/main"]),
    ("update-ref", "proj", &["update-ref", "--no-deref", "refs/heads/{n}", "HEAD"]),
];

const FIX: &str = "--- a/a.txt\n+++ b/a.txt\n@@ -1 +1 @@\n-six\n+ten\n";

fn sandbox() -> Sandbox {
    let sb = Sandbox::new();
    superproject(&sb);
    gitlink_review_md(&sb);
    sb.write("fix.patch", FIX);
    sb.write("proj/new.txt", "new\n");
    sb.git("proj", &["worktree", "add", "-q", "../linked", "plain"]);
    sb.git("proj", &["worktree", "add", "-q", "--detach", "../linked-sub", "topic"]);
    sb.git("linked-sub", &["-c", "protocol.file.allow=always", "submodule", "--quiet", "update", "--init", "--reference", "../proj/sub"]);
    sb
}

/// 每種設定：(名稱, 設定鍵值)。
fn settings(sb: &Sandbox) -> Vec<(&'static str, Vec<(&'static str, String)>)> {
    let script = |name: &str, body: &str| sb.script(name, body).display().to_string();
    for hook in ["post-checkout", "post-index-change", "reference-transaction"] {
        sb.write(&format!("hooks/{hook}"), "");
        std::fs::copy(sb.script("hook", "exit 0"), sb.path("hooks").join(hook)).unwrap();
    }
    let on = || "true".to_string();
    vec![
        ("filter clean", vec![("filter.x.clean", script("clean", "cat"))]),
        ("filter smudge", vec![("filter.x.smudge", script("smudge", "cat"))]),
        ("filter process", vec![("filter.x.process", script("process", "exit 1"))]),
        ("diff.external", vec![("diff.external", script("external", "exit 0"))]),
        ("diff textconv", vec![("diff.x.textconv", script("textconv", "cat \"$1\""))]),
        ("diff command", vec![("diff.x.command", script("command", "exit 0"))]),
        ("core.fsmonitor", vec![("core.fsmonitor", script("fsmonitor", "exit 1"))]),
        ("core.hooksPath", vec![("core.hooksPath", sb.path("hooks").display().to_string())]),
        ("pager", vec![("core.pager", script("pager", "cat")), ("pager.status", on()), ("pager.worktree", on())]),
        ("showSignature + gpg", vec![("log.showSignature", on()), ("gpg.program", script("gpg", "exit 1"))]),
        ("format.pretty + gpg", vec![("format.pretty", "%G?".into()), ("gpg.openpgp.program", script("gpg", "exit 1"))]),
    ]
}

/// 在 PTY 內執行到結束，回傳留下的標記。
fn marks_of(sb: &Sandbox, mut cmd: Command) -> (Option<i32>, String) {
    sb.clear_marks();
    make_dirty(sb, &["proj", "proj/sub", "linked", "linked-sub/sub"]);
    cmd.env("HOME", sb.path("home")).env_remove("GIT_PAGER");
    // 預設分頁器改為 `cat`，git 就不啟動分頁器；繼承的 `LESS`（例：`-R`）會讓 `less` 停在短輸出（D-286）。
    // `core.pager` 優先於 `PAGER`，「pager」一列的設定仍然有效。
    cmd.env("PAGER", "cat");
    let code = Pty::spawn(cmd, 40, 200, b"").exit_code();
    (code, sb.marks().join(","))
}

/// 執行整張表；回傳（對照組有執行程式的設定, 未信任時仍執行程式的項目）。
fn run_matrix(place: &str, dirs: &[&str]) -> (Vec<&'static str>, Vec<String>) {
    trust::start(TrustLevel::Untrusted);
    let (mut reached, mut leaked) = (Vec::new(), Vec::new());
    let names: Vec<_> = settings(&Sandbox::new()).into_iter().map(|(name, _)| name).collect();
    for (i, name) in names.into_iter().enumerate() {
        let sb = sandbox();
        for (key, value) in &settings(&sb)[i].1 {
            for dir in dirs {
                sb.git(dir, &["config", key, value]);
            }
        }
        if place == "submodule" {
            // 讓 git 盡量進入 submodule
            let outer = [("diff.submodule", "diff"), ("submodule.sub.ignore", "none"), ("submodule.recurse", "true"), ("status.submoduleSummary", "true")];
            for (key, value) in outer {
                sb.git("proj", &["config", key, value]);
            }
        }
        for (n, (label, cwd, args)) in COMMANDS.iter().enumerate() {
            let args = |who: &str| args.iter().map(|a| a.replace("{n}", &format!("{who}{n}"))).collect::<Vec<_>>();
            let (untrusted, plain) = (args("u"), args("t"));
            let guarded = repo_git::command(&sb.path(cwd), &untrusted.iter().map(String::as_str).collect::<Vec<_>>());
            let (outcome, ran) = match guarded {
                Ok(cmd) => {
                    let (code, ran) = marks_of(&sb, cmd);
                    (format!("exit {}", code.unwrap_or(-1)), ran)
                }
                Err(_) => ("skipped".to_string(), String::new()),
            };
            let mut git = Command::new("git");
            git.current_dir(sb.path(cwd)).args(plain);
            let (_, control) = marks_of(&sb, git);
            println!("| {place} | {name} | {label} | {control} | {outcome} | {ran} |");
            if !control.is_empty() && !reached.contains(&name) {
                reached.push(name);
            }
            if !ran.is_empty() {
                leaked.push(format!("{name} × {label}: {ran}"));
            }
        }
    }
    (reached, leaked)
}

#[test]
fn outer_repo_settings() {
    let (reached, leaked) = run_matrix("outer", &["proj"]);
    assert_eq!(leaked, Vec::<String>::new());
    // `diff.<name>.command`：這些命令都不使用（`--no-ext-diff`、`show` 預設停用），對照組也不會執行。
    let expected = settings(&Sandbox::new()).into_iter().map(|(name, _)| name).filter(|n| *n != "diff command");
    assert_eq!(reached, expected.collect::<Vec<_>>(), "對照組：其他每種設定都要有命令會執行");
}

#[test]
fn submodule_settings() {
    let (reached, leaked) = run_matrix("submodule", &["proj/sub", "linked-sub/sub"]);
    assert_eq!(leaked, Vec::<String>::new());
    for name in ["filter clean", "filter process", "diff.external", "diff textconv", "diff command", "core.fsmonitor"] {
        assert!(reached.contains(&name), "對照組：{name}：{reached:?}");
    }
}

/// `worktree remove` 在目標 worktree 內執行 status，要一併考慮只屬於該 worktree 的設定。
#[test]
fn per_worktree_filter_blocks_remove() {
    trust::start(TrustLevel::Untrusted);
    let sb = sandbox();
    let clean = sb.script("clean", "cat");
    sb.git("proj", &["config", "extensions.worktreeConfig", "true"]);
    sb.git("linked", &["config", "--worktree", "filter.x.clean", clean.to_str().unwrap()]);
    let args = ["worktree", "remove", "../linked"];
    if let Ok(cmd) = repo_git::command(&sb.path("proj"), &args) {
        assert_eq!(marks_of(&sb, cmd).1, "", "未信任");
    }
    let mut git = Command::new("git");
    git.current_dir(sb.path("proj")).args(args);
    assert_eq!(marks_of(&sb, git).1, "clean", "對照組");
}

/// 未信任時 `gh` 收到的環境變數，要讓它自己執行的 git 不啟動 repo 設定的程式。
/// 實測 `gh pr diff <編號>` 只執行 `git remote -v` 與 `git config --get-regexp`，這裡以同樣的命令代替。
#[test]
fn review_tools_do_not_run_repo_programs() {
    trust::start(TrustLevel::Untrusted);
    for i in 0..settings(&Sandbox::new()).len() {
        let sb = sandbox();
        let (name, pairs) = settings(&sb).swap_remove(i);
        for (key, value) in &pairs {
            sb.git("proj", &["config", key, value]);
            sb.git("proj/sub", &["config", key, value]);
        }
        let mut gh = Command::new("sh");
        gh.current_dir(sb.path("proj")).args(["-c", r"git remote -v; git config --get-regexp '^remote\..*\.gh-resolved$'; git log -1"]);
        repo_git::restrict_tool(&mut gh);
        sb.clear_marks();
        gh.env("HOME", sb.path("home"));
        let mut pty = Pty::spawn(gh, 40, 200, b"");
        pty.exit_code();
        assert_eq!(sb.marks(), Vec::<String>::new(), "{name}: {}", pty.text());
    }
}
