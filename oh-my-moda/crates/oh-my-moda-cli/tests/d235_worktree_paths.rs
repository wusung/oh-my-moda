//! D-235（REQ-189 FR-189-19、20，AC-189-22、23）：寫入目標以連結最終指向的位置判斷；
//! `EnterWorktreeTool` 的 `path` 必須是本庫登記的 linked worktree。
#![cfg(unix)]

mod d114_support;
mod d235_support;

use d235_support::*;
use serde_json::json;
use std::process::Command;

const UNREGISTERED: &str = "is not a linked worktree of this repository";

// ---- L6（AC-189-22） ----

/// 從 w1 以 Write、Edit、Bash 寫入 w1 內的 `name`。
fn writes(r: &Repos, name: &str) -> Vec<Call> {
    let path = r.str(&format!("{WT}/w1/{name}"));
    let edit = ("edit", json!({"path": path, "old_string": "", "new_string": "x"}));
    vec![r.write_call(&format!("{WT}/w1/{name}")), edit, bash(&format!("echo x > {path}"))]
}

#[test]
fn l6_dangling_links_into_another_worktree_are_denied() {
    let r = Repos::new();
    let new = r.str(&format!("{WT}/w2/new.txt"));
    for (target, at) in [(new.as_str(), "abs"), ("../w2/new.txt", "rel"), ("abs", "two"), ("../w2/dir", "dir")] {
        r.link(target, &format!("{WT}/w1/{at}"));
    }
    for name in ["abs", "rel", "two", "dir/new.txt"] {
        let out = r.session(&format!("{WT}/w1"), &[], writes(&r, name));
        (0..3).for_each(|i| out.denied(i));
        assert!(!r.exists(&format!("{WT}/w2/new.txt")) && !r.exists(&format!("{WT}/w2/dir")), "{name}");
    }
}

#[test]
fn l6_link_loops_are_denied() {
    let r = Repos::new();
    r.link("loop2", &format!("{WT}/w1/loop1"));
    r.link("loop1", &format!("{WT}/w1/loop2"));
    let out = r.session(&format!("{WT}/w1"), &[], writes(&r, "loop1"));
    (0..3).for_each(|i| assert!(!out.err(i).is_empty()));
    assert!(out.err(2).contains("worktree isolation cannot resolve"), "{:?}", out.results);
}

/// 對照：指向自己 worktree 內的懸空連結照常寫入。
#[test]
fn l6_dangling_link_inside_the_worktree_is_written() {
    let r = Repos::new();
    for (i, target) in ["ok0.txt", "ok1.txt"].iter().enumerate() {
        let link = format!("{WT}/w1/link{i}");
        r.link(&r.str(&format!("{WT}/w1/{target}")), &link);
        let call = if i == 0 { r.write_call(&link) } else { bash(&format!("echo x > {}", r.str(&link))) };
        r.session(&format!("{WT}/w1"), &[], vec![call]).ok(0);
        assert!(r.exists(&format!("{WT}/w1/{target}")), "{target}");
    }
}

/// 沒有路徑的長命令不是檔案路徑，不得因為無法解析而被拒絕。
#[test]
fn l6_long_command_without_a_path_is_allowed() {
    let r = Repos::new();
    let command = format!("echo {} > long.txt", "a/b ".repeat(2000));
    r.session(&format!("{WT}/w1"), &[], vec![bash(&command)]).ok(0);
    assert!(r.exists(&format!("{WT}/w1/long.txt")));
}

// ---- L7（AC-189-23） ----

#[track_caller]
fn assert_not_entered(r: &Repos, path: &str) {
    let out = r.session("proj", &[], vec![enter_path(path), pwd(), exit()]);
    assert!(out.err(0).contains(UNREGISTERED), "{path}：{:?}", out.results);
    out.at(1, r, "proj");
    out.err(2);
    assert!(r.state_files().is_empty(), "{path}");
}

#[test]
fn l7_only_registered_worktrees_can_be_entered() {
    type Prepare = fn(&Repos, &str);
    let prepare: [(&str, Prepare); 3] = [
        ("一般目錄", |r, t| std::fs::create_dir(r.path(t)).unwrap()),
        ("bare 庫", |r, t| r.git("", &["init", "-q", "--bare", t])),
        ("另一個 repo 的 clone", |r, t| r.git("", &["clone", "-q", "other", t])),
    ];
    for (case, prepare) in prepare {
        let r = Repos::new();
        prepare(&r, &format!("{WT}/t"));
        assert_not_entered(&r, ".claude/worktrees/t");
        r.assert_worktrees_intact(case);
    }
    let r = Repos::new();
    std::fs::create_dir(r.path(&format!("{WT}/w1/sub"))).unwrap();
    for path in [".claude/worktrees/w1/sub", ".git", ".git/worktrees/w1", ".", &r.str("proj"), &r.str("other/.claude/worktrees/ow")] {
        assert_not_entered(&r, path);
    }
    // 不存在的路徑沒有登記可比對。
    let out = r.session("proj", &[], vec![enter_path(".claude/worktrees/none"), pwd()]);
    out.err(0);
    out.at(1, &r, "proj");
    // 對照：登記的 worktree 可以進入。
    let out = r.session("proj", &[], vec![enter_path(".claude/worktrees/w1"), pwd()]);
    out.ok(0);
    out.at(1, &r, &format!("{WT}/w1"));
}

/// 路徑含換行：`git worktree list` 的輸出不得被誤切。
#[test]
fn l7_newline_in_the_path_is_handled() {
    let r = Repos::new();
    let odd = format!("{WT}/a\nworktree b");
    r.git("proj", &["worktree", "add", "-q", "-b", "odd", &r.str(&odd)]);
    let calls = vec![enter_path(".claude/worktrees/a\nworktree b"), r.write_call(&format!("{WT}/w2/new")), exit(), pwd()];
    let out = r.session("proj", &[], calls);
    out.ok(0);
    out.denied(1);
    out.ok(2);
    out.at(3, &r, "proj");
    // 從 w1 寫入名稱含換行的 worktree 也要拒絕。
    r.session(&format!("{WT}/w1"), &[], vec![r.write_call(&format!("{odd}/new"))]).denied(0);
}

/// 無法列出 worktree 時不放寬：目前 worktree 內照常寫入，其他位置拒絕；離開回報錯誤。
#[test]
fn listing_failure_does_not_loosen_isolation() {
    let r = Repos::new();
    let git = Command::new("sh").args(["-c", "command -v git"]).output().unwrap();
    let git = String::from_utf8(git.stdout).unwrap();
    let fake = r.script("git", &format!("[ \"$1 $2\" = 'worktree list' ] && [ -e '{}' ] && exit 1\nexec {} \"$@\"", r.str("fail"), git.trim()));
    let path = format!("{}:{}", fake.parent().unwrap().display(), std::env::var("PATH").unwrap());
    let mut r = r;
    r.0.env("PATH", &path);
    let fail = bash(&format!("touch '{}'", r.str("fail")));
    let calls = vec![
        enter("n1"),
        fail,
        r.write_call(&format!("{WT}/w2/new")),
        r.write_call(&format!("{WT}/worktree-n1/own")),
        exit(),
        pwd(),
    ];
    let out = r.session("proj", &[], calls);
    assert!(out.err(2).contains("worktree isolation could not list"), "{:?}", out.results);
    out.ok(3);
    assert!(out.err(4).contains("git worktree list"), "{:?}", out.results);
    out.at(5, &r, &format!("{WT}/worktree-n1"));
    assert!(!r.exists(&format!("{WT}/w2/new")));
}
