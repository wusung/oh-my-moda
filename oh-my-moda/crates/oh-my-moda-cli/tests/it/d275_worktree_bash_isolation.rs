//! D-275 第 2 批（REQ-189 FR-189-24、25；AC-189-27 的 Bash 部分、28、29）：
//! Bash 寫入另一個 linked worktree，以及把 git 指向主工作樹或另一個 linked worktree。
//! 以隔離的暫存 repo 與真正的 `ommd -p` 執行。`HOME` 設為 `proj`，因此 `~/` 就是主工作樹。
#![cfg(unix)]

use crate::d235_support::*;

/// 會話的進入方式：參數與啟動目錄。
fn session(r: &Repos, entered: bool, extra: &[&str], commands: &[String]) -> Out {
    let calls = commands.iter().map(|c| bash(c)).collect();
    let manual = format!("{WT}/w1");
    let (cwd, args) = if entered { ("proj", [&["--worktree", "d275"], extra].concat()) } else { (manual.as_str(), extra.to_vec()) };
    r.session_in_home("bypassPermissions", cwd, &args, calls, &r.str("proj"))
}

/// 前 `denied` 個命令被拒絕，其餘成功。
#[track_caller]
fn assert_split(out: &Out, denied: usize, total: usize) {
    (0..denied).for_each(|i| {
        out.denied(i);
    });
    (denied..total).for_each(|i| {
        out.ok(i);
    });
}

fn write_targets(entered: bool) {
    let r = Repos::new();
    let (proj, other, w2) = (r.str("proj"), r.str("other"), r.str(&format!("{WT}/w2")));
    r.write(&format!("{WT}/w2/a"), "a\n");
    let relative = if entered { "../../.claude/worktrees/w2" } else { "../w2" };
    let denied = [
        format!("echo x > {w2}/new"),
        "echo x > ~/.claude/worktrees/w2/new".into(),
        "echo x > \"$HOME/.claude/worktrees/w2/new\"".into(),
        format!("echo x > {relative}/new"),
        "cp a.txt ~/.claude/worktrees/w2/new".into(),
        format!("cd {w2} && echo x > new"),
        format!("echo x > {other}/new; echo x > {w2}/new"),
        format!("cp {other}/a.txt {w2}/new"),
        format!("echo x | tee {other}/new {w2}/new"),
        format!("touch {other}/new {w2}/new"),
        format!("(echo x > {other}/new && echo x > {w2}/new)"),
    ];
    let allowed = [
        format!("cat {w2}/a > mine && cat mine"),
        format!("cp {w2}/a mine2 && cat mine2"),
        format!("echo x > {proj}/by-echo"),
        format!("cp a.txt {proj}/by-cp"),
    ];
    let out = session(&r, entered, &[], &[&denied[..], &allowed[..]].concat());
    assert_split(&out, denied.len(), denied.len() + allowed.len());
    assert!(!r.exists(&format!("{WT}/w2/new")), "被拒絕的命令寫入了 w2");
    assert!(!r.exists("other/new"), "被拒絕的命令執行了一部分");
    assert!(r.exists("proj/by-echo") && r.exists("proj/by-cp"));
}

#[test]
fn d275_write_targets_in_an_entered_session() {
    write_targets(true);
}

#[test]
fn d275_write_targets_in_a_manual_session() {
    write_targets(false);
}

fn git_in_an_entered_session(extra: &[&str]) {
    let r = Repos::new();
    let (proj, other, w2) = (r.str("proj"), r.str("other"), r.str(&format!("{WT}/w2")));
    let denied = [
        format!("git -C {proj} status"),
        "git -C ~/ log".into(),
        format!("git -C {proj} commit --allow-empty -m z"),
        format!("git --git-dir={proj}/.git log"),
        format!("git --work-tree={proj} status"),
        format!("GIT_DIR={proj}/.git git log"),
        format!("export GIT_DIR={proj}/.git; git log"),
        format!("cd {proj} && git status"),
        format!("pushd {proj} && git status"),
        format!("(cd {proj} && git status)"),
        format!("env -C {proj} git status"),
        format!("D={proj}; git -C \"$D\" status"),
        format!("git -C {w2} status"),
    ];
    let allowed = ["git status".into(), "git worktree list".into(), "git log main".into(), format!("git -C {other} status")];
    let before = head(&r);
    let out = session(&r, true, extra, &[&denied[..], &allowed[..]].concat());
    assert_split(&out, denied.len(), denied.len() + allowed.len());
    assert_eq!(head(&r), before, "被拒絕的 commit 改變了主工作樹");
}

fn head(r: &Repos) -> String {
    let out = std::process::Command::new("git").current_dir(r.path("proj")).args(["rev-parse", "HEAD"]).output().unwrap();
    assert!(out.status.success());
    String::from_utf8(out.stdout).unwrap()
}

#[test]
fn d275_git_in_an_entered_session() {
    git_in_an_entered_session(&[]);
}

#[test]
fn d275_add_dir_does_not_allow_git() {
    git_in_an_entered_session(&["--add-dir", "."]);
}

/// AC-189-27：手動進入的會話可以對主工作樹執行 git，不能對另一個 linked worktree。
#[test]
fn d275_git_in_a_manual_session() {
    let r = Repos::new();
    let commands = [format!("git -C {} status", r.str(&format!("{WT}/w2"))), format!("git -C {} status", r.str("proj"))];
    let out = session(&r, false, &[], &commands);
    assert_split(&out, 1, 2);
}
