//! D-114（FR-293-11）：未信任時，repo 設定的 pager 與條件式 include 不得讓 git 執行程式。
#![cfg(unix)]

use crate::d114_support::pty::Pty;
use crate::d114_support::*;
use std::process::Command;
use crate::d114_support;

const WORKTREE_GITDIR: &str = "gitdir:**/worktrees/**";

/// 在 `config` 加上條件式 include；引入的檔案設定 `filter.x.smudge`。
fn conditional_smudge(sb: &Sandbox, condition: &str) {
    sb.repo("proj");
    sb.write("proj/.gitattributes", "*.txt filter=x\n");
    sb.git("proj", &["add", ".gitattributes"]);
    sb.git("proj", &["commit", "-q", "-m", "attributes"]);
    let smudge = sb.script("smudge", "cat");
    sb.write("extra.cfg", &format!("[filter \"x\"]\n\tsmudge = {}\n", smudge.display()));
    let extra = sb.path("extra.cfg");
    sb.git("proj", &["config", &format!("includeIf.{condition}.path"), extra.to_str().unwrap()]);
}

/// 對照組直接在 PTY 內執行 git：ommd 不讓 git 接觸終端機，已信任時也不會啟動 pager。
#[track_caller]
fn assert_pager_not_started(config: impl Fn(&str) -> Vec<(&'static str, String)>) {
    let sb = Sandbox::new();
    sb.repo("proj");
    let pager = sb.script("pager", "cat");
    for (key, value) in config(pager.to_str().unwrap()) {
        sb.git("proj", &["config", key, &value]);
    }

    let mut git = Command::new("git");
    git.current_dir(sb.path("proj")).env("HOME", sb.path("home")).env_remove("GIT_PAGER");
    git.args(["worktree", "add", "-b", "control", "../control"]);
    let mut pty = Pty::spawn(git, 40, 200, b"");
    assert_eq!(pty.exit_code(), Some(0), "{}", pty.text());
    assert_eq!(sb.marks(), ["pager"], "對照組：{}", pty.text());
    sb.clear_marks();

    let mut pty = Pty::start(&sb, &["-p", "hi", "--worktree", "one"]);
    assert_eq!(pty.exit_code(), Some(0), "{}", pty.text());
    assert_eq!(sb.marks(), Vec::<String>::new(), "{}", pty.text());
    assert!(sb.path("proj/.ommd-worktrees/one/a.txt").exists());
}

#[test]
fn pager_worktree_program_is_not_started() {
    assert_pager_not_started(|pager| vec![("pager.worktree", pager.into())]);
}

#[test]
fn core_pager_is_not_started() {
    assert_pager_not_started(|pager| vec![("pager.worktree", "true".into()), ("core.pager", pager.into())]);
}

/// 條件在主 checkout 不成立、在新 worktree 內才成立。
#[track_caller]
fn assert_blocks_print_worktree(condition: &str) {
    let sb = Sandbox::new();
    conditional_smudge(&sb, condition);
    let r = sb.run(&["-p", "hi", "--worktree", "one"]);
    assert_eq!((r.code, sb.marks()), (Some(1), vec![]), "{}", r.stderr);
    assert!(!sb.path("proj/.ommd-worktrees/one").exists());
    let r = sb.run(&["-p", "hi", "--worktree", "one", "--trust-workspace"]);
    assert_eq!((r.code, sb.marks()), (Some(0), vec!["smudge".to_string()]), "對照組：{}", r.stderr);
}

#[test]
fn include_if_gitdir_blocks_print_worktree() {
    assert_blocks_print_worktree(WORKTREE_GITDIR);
}

#[test]
fn include_if_onbranch_blocks_print_worktree() {
    assert_blocks_print_worktree("onbranch:one");
}

#[test]
fn conditional_include_blocks_enter_worktree_tool() {
    let sb = Sandbox::new();
    conditional_smudge(&sb, WORKTREE_GITDIR);
    sb.write("proj/.claude/settings.json", r#"{"worktree":{"baseRef":"head"}}"#);
    let created = sb.path("proj/.claude/worktrees/worktree-x");
    let args = ["-p", ENTER_WORKTREE, "--permission-mode", "bypassPermissions", "--output-format", "stream-json"];
    let r = sb.run(&args);
    assert_eq!((r.code, sb.marks()), (Some(0), vec![]), "{}", r.stderr);
    assert!(r.stdout.contains("skipped git"), "工具必須執行到 git 檢查：{}", r.stdout);
    assert!(!created.exists());
    let r = sb.run(&[&args[..], &["--trust-workspace"]].concat());
    assert_eq!((r.code, sb.marks()), (Some(0), vec!["smudge".to_string()]), "對照組：{}{}", r.stdout, r.stderr);
    assert!(created.join("a.txt").exists());
}

/// 使用者自己的全域 `includeIf` 不受影響。
#[test]
fn global_conditional_include_is_allowed() {
    let sb = Sandbox::new();
    sb.repo("proj");
    sb.write("home/extra.cfg", "[user]\n\tname = someone\n");
    sb.write("home/.gitconfig", &format!("[includeIf \"{WORKTREE_GITDIR}\"]\n\tpath = extra.cfg\n"));
    let r = sb.run(&["-p", "hi", "--worktree", "one"]);
    assert_eq!(r.code, Some(0), "{}", r.stderr);
    assert!(sb.path("proj/.ommd-worktrees/one/a.txt").exists());
}

/// 建立失敗時仍看得到 git 的錯誤訊息。
#[test]
fn worktree_failure_shows_git_error() {
    let sb = Sandbox::new();
    sb.repo("proj");
    sb.git("proj", &["branch", "one"]);
    let r = sb.run(&["-p", "hi", "--worktree", "one"]);
    assert_eq!(r.code, Some(1));
    assert!(r.stderr.contains("a branch named 'one' already exists"), "{}", r.stderr);
}

const ENTER: [&str; 6] = ["-p", ENTER_WORKTREE, "--permission-mode", "bypassPermissions", "--output-format", "stream-json"];

/// 未信任時，各種 `worktree.baseRef`（D-152）都能建立 worktree，且不執行 repo 的 hook。
#[test]
fn enter_worktree_resolves_base_ref_without_running_hooks() {
    for (settings, trusted) in [
        ("{}", false),
        (r#"{"worktree":{"baseRef":"head"}}"#, false),
        (r#"{"worktree":{"base_ref":"main"}}"#, false),
        ("{}", true),
    ] {
        let sb = Sandbox::new();
        sb.repo("proj");
        sb.script("post-checkout", "exit 0");
        sb.git("proj", &["config", "core.hooksPath", sb.path("bin").to_str().unwrap()]);
        sb.write("proj/.claude/settings.json", settings);
        let trust: &[&str] = if trusted { &["--trust-workspace"] } else { &[] };
        let r = sb.run(&[&ENTER[..], trust].concat());
        assert_eq!(r.code, Some(0), "{settings}：{}", r.stderr);
        assert!(sb.path("proj/.claude/worktrees/worktree-x/a.txt").exists(), "{settings}：{}", r.stdout);
        // 已信任亦同：內部 git 不執行 repo 的 hook（D-385）。
        assert_eq!(sb.marks(), Vec::<String>::new(), "{settings}：{:?}", sb.marks());
    }
}

/// `worktree.baseRef` 來自設定檔，不得成為 git 的選項。
#[test]
fn base_ref_is_never_a_git_option() {
    for trust in [&[][..], &["--trust-workspace"]] {
        let sb = Sandbox::new();
        sb.repo("proj");
        sb.write("proj/.claude/settings.json", r#"{"worktree":{"baseRef":" --lock"}}"#);
        let r = sb.run(&[&ENTER[..], trust].concat());
        assert!(r.stdout.contains("worktree.baseRef must be a git revision"), "{trust:?}：{}{}", r.stdout, r.stderr);
        assert!(!sb.path("proj/.claude/worktrees/worktree-x").exists());
    }
}
