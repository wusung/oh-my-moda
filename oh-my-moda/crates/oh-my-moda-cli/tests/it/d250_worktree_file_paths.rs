//! D-250 第 1 批（REQ-189 FR-189-19、23）：進入 worktree 之後，Write、Edit 目標的各種寫法，
//! 以及互動模式中與核准的先後順序。
#![cfg(unix)]

use crate::d235_support::*;
use crate::d248_support::Bg;
use crate::d251_support::*;
use serde_json::json;
use crate::d248_support;
use crate::d235_support;
use crate::d251_support;

const SIDE: &str = "proj/.ommd-worktrees/side";

fn write_as(path: &str) -> Call {
    ("write", json!({"path": path, "content": "x"}))
}

fn edit_as(path: &str) -> Call {
    ("edit", json!({"path": path, "old_string": "one", "new_string": "two"}))
}

// ---- L6 ----

#[test]
fn l6_every_spelling_of_a_main_tree_path_is_denied() {
    let mut r = Repos::new();
    let home = r.str("");
    r.0.env("HOME", home.trim_end_matches('/'));
    let own = &format!("{WT}/w1");
    r.link(&r.str("proj/a.txt"), &format!("{own}/file"));
    r.link(&r.str("proj"), &format!("{own}/dir"));
    r.link("../../../missing.txt", &format!("{own}/dangling"));
    r.link("dangling", &format!("{own}/two"));
    let new = ["../../../f", "~/proj/f", "dir/f", "dir/no/such/f", "dangling", "two", "./x/../../../../f"];
    let mut calls = vec![enter_path(&r.str(own))];
    calls.extend(new.map(write_as));
    calls.extend(["../../../a.txt", "~/proj/a.txt", "file", "dir/a.txt"].map(edit_as));
    calls.push(write_as("file"));
    let last = calls.len();
    calls.push(write_as("own.txt"));
    let out = r.session("proj", &[], calls);
    out.ok(0);
    (1..last).for_each(|i| out.denied(i));
    out.ok(last);
    assert!(r.exists(&format!("{own}/own.txt")));
    assert!(["f", "no", "missing.txt"].iter().all(|f| !r.exists(&format!("proj/{f}"))));
    assert_eq!(std::fs::read_to_string(r.path("proj/a.txt")).unwrap(), "one\n");
}

/// 等待核准期間，路徑中的目錄被換成指向主工作樹的連結。
#[test]
fn l6_path_replaced_while_asking_is_denied() {
    let r = Repos::new();
    let mut chat = Chat::start_in("default", &r, "proj", &["--worktree", "side"]);
    std::fs::create_dir(r.path(&format!("{SIDE}/dir"))).unwrap();
    let (out, _) = chat.turn_asked(vec![r.write_call(&format!("{SIDE}/dir/new"))], |_| {
        std::fs::remove_dir(r.path(&format!("{SIDE}/dir"))).unwrap();
        r.link(&r.str("proj"), &format!("{SIDE}/dir"));
        "y"
    });
    out.denied(0);
    assert!(!r.exists("proj/new"));
}

// ---- L4 ----

/// `turn` 遇到核准畫面會逾時，所以通過表示沒有詢問。
#[test]
fn l4_denied_without_asking() {
    let r = Repos::new();
    let mut chat = Chat::start_in("default", &r, "proj", &["--worktree", "side"]);
    let calls = || vec![r.write_call("proj/new"), edit_as(&r.str("proj/a.txt")), r.write_call(&format!("{WT}/w2/new"))];
    for _ in 0..2 {
        let out = chat.turn(calls());
        (0..3).for_each(|i| out.denied(i));
        chat.clear("/clear");
    }
    assert!(!r.exists("proj/new") && !r.exists(&format!("{WT}/w2/new")));
    // 對照：寫入目前的 worktree 照常詢問。
    let (out, screen) = chat.turn_asked(vec![r.write_call(&format!("{SIDE}/new"))], |_| "y");
    out.ok(0);
    assert_eq!(screen.matches(QUESTION).count(), 1, "{screen}");
}

/// 計畫檔由 ExitPlanMode 自己寫入，不經過 Write，位於主工作樹時也照常寫入。
#[test]
fn plan_file_in_the_main_tree_is_still_written() {
    let r = Repos::new();
    let settings = json!({"permissions": {"plansDirectory": r.str("proj/plans")}}).to_string();
    let mut chat = Chat::start_in("plan", &r, "proj", &["--worktree", "side", "--settings", &settings]);
    let plan = vec![("ExitPlanMode", json!({"plan": "1. do it"}))];
    let (out, _) = chat.turn_asked_with("keep-planning", plan, |_| "1");
    assert!(out.ok(0).contains("plan_approved"), "{:?}", out.results);
    assert_eq!(std::fs::read_dir(r.path("proj/plans")).unwrap().count(), 1);
}

/// `--background --worktree` 與 `respawn` 沿用 worktree 狀態（D-248），因此同樣受限。
#[test]
fn background_session_in_a_worktree_is_isolated() {
    let mut bg = Bg::new();
    let calls = |bg: &Bg, own: &str| ["proj/new", &format!("{WT}/w2/new"), &format!("{SIDE}/{own}")].map(|f| bg.write_call(f)).to_vec();
    let first = calls(&bg, "one");
    let done = bg.background_in("proj", &["--worktree", "side", "--trust-workspace", "go"], first);
    let again = calls(&bg, "two");
    let respawned = bg.respawn(&done.id, again);
    for out in [&done.out, &respawned.out] {
        assert_eq!(out.results.len(), 3, "{}", out.stderr);
        out.denied(0);
        out.denied(1);
        out.ok(2);
    }
    assert!(!bg.exists("proj/new") && bg.exists(&format!("{SIDE}/one")) && bg.exists(&format!("{SIDE}/two")));
}
