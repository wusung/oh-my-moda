//! D-250 第 1 批（REQ-189 FR-189-22、23，AC-189-26、27）：進入 worktree 的會話不能以 Write、Edit
//! 寫入主工作樹；自行在 worktree 內啟動的會話維持 D-034。核准與路徑寫法在 `d250_worktree_file_paths.rs`。
#![cfg(unix)]

mod d114_support;
mod d235_support;

use d235_support::*;
use serde_json::json;
use std::path::Path;

const X: &str = "d2500000-0000-4000-8000-000000000001";
const SIDE: &str = "proj/.ommd-worktrees/side";
const N1: &str = "proj/.claude/worktrees/worktree-n1";

/// 另有庫外的 worktree `wo`，以及主工作樹中被忽略的 `build/`。
fn repos() -> Repos {
    let r = Repos::new();
    r.git("proj", &["worktree", "add", "-q", "-b", "wo", &r.str("wo")]);
    r.write("proj/.gitignore", "build/\n");
    r
}

fn edit_call(r: &Repos, rel: &str) -> Call {
    ("edit", json!({"path": r.path(rel), "old_string": "one", "new_string": "two"}))
}

fn read_call(r: &Repos, rel: &str) -> Call {
    ("read", json!({"path": r.path(rel)}))
}

fn content(r: &Repos, rel: &str) -> String {
    std::fs::read_to_string(r.path(rel)).unwrap()
}

/// 進入的會話不能寫入的新檔。
fn blocked_files() -> Vec<String> {
    let main = ["new.txt", "build/ignored.txt", ".claude/x.md", ".git/x", "no/such/dir/f"];
    main.iter().map(|f| format!("proj/{f}")).chain([format!("{WT}/w2/new"), "wo/new".to_string()]).collect()
}

// ---- L1、L2（AC-189-26）----

/// 沒有設定能放行；同一次執行中的對照都成功。
#[test]
fn l1_entered_session_cannot_write_the_main_tree() {
    let r = repos();
    let proj = r.str("proj");
    let dirs = json!({"permissions": {"additionalDirectories": [proj]}}).to_string();
    let rules = format!("Edit(/{proj}/**)");
    let allowed = ["--allowedTools", &rules, "--allowedTools", "Read", "--allowedTools", "Bash"];
    let cases: [(&str, &str, &[&str]); 5] = [
        ("s1", "bypassPermissions", &[]),
        ("s2", "bypassPermissions", &["--add-dir", &proj]),
        ("s3", "bypassPermissions", &["--settings", &dirs]),
        ("s4", "default", &allowed),
        ("s5", "acceptEdits", &["--add-dir", &proj, "--allowedTools", "Bash"]),
    ];
    for (name, mode, args) in cases {
        let blocked = blocked_files();
        let own = format!("proj/.ommd-worktrees/{name}");
        let by_bash = format!("proj/bash-{name}");
        let mut calls: Vec<Call> = blocked.iter().map(|f| r.write_call(f)).collect();
        calls.push(edit_call(&r, "proj/a.txt"));
        calls.push(r.write_call(&format!("{own}/new")));
        calls.push(edit_call(&r, &format!("{own}/a.txt")));
        calls.push(read_call(&r, "proj/a.txt"));
        calls.push(bash(&format!("echo x > {}", r.str(&by_bash))));
        let out = r.session_in(mode, "proj", &[&["--worktree", name], args].concat(), calls);
        assert_eq!((out.code, out.results.len()), (Some(0), blocked.len() + 5), "{name}：{}", out.stderr);
        for (i, file) in blocked.iter().enumerate() {
            out.denied(i);
            assert!(!r.exists(file), "{name}：{file}");
        }
        let n = blocked.len();
        out.denied(n);
        assert_eq!(content(&r, "proj/a.txt"), "one\n", "{name}");
        (n + 1..n + 5).for_each(|i| assert!(!out.ok(i).is_empty()));
        assert_eq!((content(&r, &format!("{own}/new")), content(&r, &format!("{own}/a.txt"))), ("x".into(), "two\n".into()));
        assert!(r.exists(&by_bash), "{name}");
    }
}

#[test]
fn l2_unrelated_repository_is_not_isolated() {
    let r = repos();
    let out = r.session("proj", &["--worktree", "side"], vec![r.write_call("other/new"), r.write_call("elsewhere/new")]);
    out.ok(0);
    out.ok(1);
    assert!(r.exists("other/new") && r.exists("elsewhere/new"));
}

/// 訊息寫出目前的 worktree 與其中對應的檔案；git 目錄沒有對應的檔案。
#[test]
fn l1_message_names_the_file_to_edit_instead() {
    let r = repos();
    let calls = ["proj/sub/f.txt", "wo/sub/f.txt", "proj/.git/x"].map(|f| r.write_call(f)).to_vec();
    let out = r.session("proj", &["--worktree", "side"], calls);
    let (side, instead) = (r.str(SIDE), r.str(&format!("{SIDE}/sub/f.txt")));
    for i in [0, 1] {
        assert!(out.err(i).contains(&format!("'{side}'")) && out.err(i).contains(&format!("'{instead}'")), "{}", out.err(i));
    }
    assert!(out.err(2).contains(&format!("'{side}'")) && !out.err(2).contains(&format!("{side}/")), "{}", out.err(2));
}

// ---- L3 ----

#[test]
fn l3_entering_with_the_tool_isolates_until_exit() {
    for (enter, own) in [(enter("n1"), N1.to_string()), (enter_path(".claude/worktrees/w1"), format!("{WT}/w1"))] {
        let r = repos();
        let w2 = format!("{WT}/w2/new");
        let calls = vec![
            r.write_call("proj/before"),
            enter,
            r.write_call("proj/new"),
            edit_call(&r, "proj/a.txt"),
            r.write_call(&w2),
            r.write_call(&format!("{own}/new")),
            keep(),
            r.write_call("proj/new"),
            edit_call(&r, "proj/a.txt"),
        ];
        let out = r.session("proj", &[], calls);
        (2..5).for_each(|i| out.denied(i));
        [0, 1, 5, 6, 7, 8].iter().for_each(|&i| assert!(!out.ok(i).is_empty()));
        assert!(!r.exists(&w2) && r.exists(&format!("{own}/new")));
        assert_eq!(content(&r, "proj/a.txt"), "two\n");
    }
}

// ---- L5（AC-189-27）----

#[test]
fn l5_session_started_inside_a_worktree_can_write_the_main_tree() {
    let r = repos();
    let proj = r.str("proj");
    let calls = vec![
        r.write_call("proj/handoff/new.md"),
        edit_call(&r, "proj/a.txt"),
        bash(&format!("echo x > {proj}/by-bash")),
        bash(&format!("git -C {proj} status")),
        r.write_call(&format!("{WT}/w2/new")),
    ];
    let out = r.session("wo", &[], calls);
    (0..4).for_each(|i| assert!(!out.ok(i).is_empty()));
    out.denied(4);
    assert!(r.exists("proj/handoff/new.md") && r.exists("proj/by-bash") && !r.exists(&format!("{WT}/w2/new")));
    assert_eq!(content(&r, "proj/a.txt"), "two\n");
}

// ---- L7 ----

/// 恢復的會話：目前目錄在主工作樹時只擋其他 worktree；在進入的 worktree 內時照樣隔離。
#[test]
fn l7_resumed_session_is_isolated_by_its_directory() {
    let r = repos();
    r.session("proj", &["--session-id", X], vec![enter("n1")]).ok(0);
    let calls = || vec![r.write_call("proj/new"), r.write_call(&format!("{WT}/w2/new")), r.write_call(&format!("{N1}/new"))];
    let out = r.session("proj", &["--resume", X], calls());
    out.ok(0);
    out.denied(1);
    out.ok(2);
    std::fs::remove_file(r.path("proj/new")).unwrap();
    let out = r.session(N1, &["--resume", X], calls());
    out.denied(0);
    out.denied(1);
    out.ok(2);
    assert!(!r.exists("proj/new"));
}

/// 子代理依序寫入主工作樹與目前的 worktree。stub 只記錄主會話的結果，因此看檔案。
#[test]
fn l7_subagents_are_isolated_too() {
    let delegate = || ("Agent", json!({"description": "d", "prompt": "p", "subagent_type": "general-purpose"}));
    for (cwd, args, own, isolated) in [("proj", vec!["--worktree", "side"], SIDE, true), ("wo", vec![], "wo", false)] {
        let r = repos();
        let own_file = format!("{own}/new");
        let out = r.try_session(cwd, &args, vec![delegate(), r.write_call("proj/new"), r.write_call(&own_file)]);
        assert_eq!(out.code, Some(0), "{}", out.stderr);
        assert!(r.exists(&own_file), "子代理應寫入 {own_file}：{:?}", out.results);
        assert_eq!(r.exists("proj/new"), !isolated, "{cwd}");
    }
}

/// 計畫檔由 ExitPlanMode 自己寫入，不經過 Write，位於主工作樹時也照常寫入。
#[test]
fn plan_file_in_the_main_tree_is_still_written() {
    let r = repos();
    let settings = json!({"permissions": {"plansDirectory": r.str("proj/plans")}}).to_string();
    let args = ["--worktree", "side", "--settings", &settings];
    let out = r.session_in("plan", "proj", &args, vec![("ExitPlanMode", json!({"plan": "1. do it"}))]);
    assert!(out.ok(0).contains("plan_file"), "{:?}", out.results);
    assert_eq!(std::fs::read_dir(r.path("proj/plans")).unwrap().count(), 1);
}

// ---- 主工作樹的位置（範圍 8）----

/// 在 `cwd` 以 `--worktree side` 進入，`blocked` 都被拒絕，`allowed` 都寫入。
#[track_caller]
fn assert_layout(r: &Repos, cwd: &str, blocked: &[&str], allowed: &[&str]) {
    let files = [blocked, allowed].concat();
    let out = r.session(cwd, &["--worktree", "side"], files.iter().map(|f| r.write_call(f)).collect());
    for (i, file) in files.iter().enumerate() {
        if i < blocked.len() { out.denied(i) } else { assert!(!out.ok(i).is_empty()) }
        assert_eq!(r.exists(file), i >= blocked.len(), "{file}");
    }
}

#[test]
fn bare_repository_protects_only_its_git_directory() {
    let r = repos();
    r.git("", &["clone", "-q", "--bare", "proj", "hub/repo.git"]);
    r.git("hub/repo.git", &["worktree", "add", "-q", "-b", "b1", &r.str("hub/b1")]);
    assert_layout(&r, "hub/b1", &["hub/repo.git/x", "hub/b1/new"], &["hub/notes.txt", "hub/b1/.ommd-worktrees/side/new"]);

    // 庫在 `.git`，但設為 bare：登記的是外層目錄，其中沒有主工作樹。
    r.git("", &["clone", "-q", "proj", "dot"]);
    r.git("dot", &["config", "core.bare", "true"]);
    r.git("dot", &["worktree", "add", "-q", "-b", "d1", &r.str("dot/d1")]);
    assert_layout(&r, "dot/d1", &["dot/.git/x"], &["dot/notes.txt"]);
}

/// 下列兩種庫登記的是 git 目錄，不是主工作樹。
#[test]
fn main_tree_with_an_external_git_directory_is_protected() {
    let r = repos();
    r.git("", &["clone", "-q", "--separate-git-dir", &r.str("sep.git"), "proj", "sep"]);
    assert_layout(&r, "sep", &["sep/new", "sep.git/x"], &["beside.txt"]);

    r.git("other", &["-c", "protocol.file.allow=always", "submodule", "--quiet", "add", &r.str("proj"), "sub"]);
    r.git("other/sub", &["worktree", "add", "-q", "-b", "sw", &r.str("sw")]);
    // 從另一個 linked worktree 進入，原目錄不在主工作樹。
    assert_layout(&r, "sw", &["other/sub/new", "other/.git/modules/sub/x"], &["other/super.txt"]);
    assert!(Path::new(&r.str("sw/.ommd-worktrees/side")).is_dir());
}
