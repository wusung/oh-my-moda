//! D-249（REQ-189 FR-189-26，AC-189-24、25、31）：互動模式的核准，以及 `/clear` 後的 `keep`、`remove`。
#![cfg(unix)]

use crate::d235_support::*;
use crate::d251_support::*;
use crate::d235_support;
use crate::d251_support;

const X: &str = "d2490000-0000-4000-8000-000000000002";
const N1: &str = "proj/.claude/worktrees/worktree-n1";
const SIDE: &str = "proj/.ommd-worktrees/side";

/// 以 `--worktree side` 啟動，權限模式為 `mode`；`pwd` 不詢問。
fn start(mode: &str, r: &Repos) -> Chat {
    Chat::start_in(mode, r, "proj", &["--worktree", "side", "--allowedTools", "Bash(pwd)"])
}

#[track_caller]
fn assert_kept(r: &Repos, files: &[&str]) {
    for file in files {
        assert_eq!(std::fs::read_to_string(r.path(&format!("{SIDE}/{file}"))).unwrap(), "x", "{file}");
    }
    assert!(r.has_branch("side"));
}

// ---- AC-189-31 ----

#[test]
fn l1_discarding_changes_asks_once() {
    for mode in ["default", "acceptEdits"] {
        let r = Repos::new();
        let mut chat = start(mode, &r);
        r.write(&format!("{SIDE}/new.txt"), "x");
        let check = |answer| {
            move |screen: &str| {
                assert!(screen.contains("1 uncommitted file") && screen.contains("discard_changes: true"), "{screen}");
                answer
            }
        };

        let (out, screen) = chat.turn_asked(vec![discard(), pwd()], check("n"));
        assert!(out.err(0).contains("denied"), "{:?}", out.results);
        out.at(1, &r, SIDE);
        assert_kept(&r, &["new.txt"]);
        assert_eq!((screen.matches(QUESTION).count(), screen.matches("[y/N]").count()), (1, 0), "{screen}");

        let (out, screen) = chat.turn_asked(vec![discard(), pwd()], check("y"));
        out.ok(0);
        out.at(1, &r, "proj");
        assert_eq!((screen.matches(QUESTION).count(), screen.matches("[y/N]").count()), (1, 0), "{screen}");
        assert!(!r.exists(SIDE) && !r.has_branch("side"));
    }
}

/// plan 與 `auto` 模式都先詢問（`auto` 不看分類器）：拒絕則保留，同意才移除。
#[test]
fn l1_plan_and_auto_ask_before_discarding() {
    for mode in ["plan", "auto"] {
        for (commit, count) in [(false, "1 uncommitted file"), (true, "1 commit")] {
            let r = Repos::new();
            let mut chat = start(mode, &r);
            if commit {
                r.git(SIDE, &["commit", "-q", "--allow-empty", "-m", "work"]);
            } else {
                r.write(&format!("{SIDE}/new.txt"), "x");
            }
            let (out, screen) = chat.turn_asked(vec![discard()], |_| "n");
            assert!(out.err(0).contains("denied"), "{mode}：{:?}", out.results);
            assert!(screen.contains(count) && screen.matches(QUESTION).count() == 1, "{mode}：{screen}");
            assert_kept(&r, if commit { &[] } else { &["new.txt"] });
            assert_eq!(r.subject("side") == "work", commit, "{mode}");

            let (out, screen) = chat.turn_asked(vec![discard()], |_| "y");
            out.ok(0);
            assert_eq!(screen.matches(QUESTION).count(), 1, "{mode}：{screen}");
            assert!(!r.exists(SIDE) && !r.has_branch("side"), "{mode}");
        }
    }
}

/// 沒有變更、`keep`，或沒有 `discard_changes`：都不詢問。`turn` 遇到詢問會逾時。
#[test]
fn l1_other_calls_do_not_ask() {
    let r = Repos::new();
    let mut chat = start("default", &r);
    chat.turn(vec![exit()]).ok(0);
    assert!(!r.exists(SIDE) && !r.has_branch("side"));
    drop(chat);

    let mut chat = start("default", &r);
    r.write(&format!("{SIDE}/new.txt"), "x");
    let out = chat.turn(vec![exit(), pwd(), keep(), pwd()]);
    assert!(out.err(0).contains("1 uncommitted file"), "{:?}", out.results);
    out.at(1, &r, SIDE);
    out.ok(2);
    out.at(3, &r, "proj");
    assert_kept(&r, &["new.txt"]);
}

// ---- L4：核准後到移除前的重新檢查 ----

#[test]
fn l4_changes_made_while_asking_are_not_removed() {
    let r = Repos::new();
    let mut chat = start("default", &r);
    r.write(&format!("{SIDE}/new.txt"), "x");
    let (out, _) = chat.turn_asked(vec![discard(), pwd()], |_| {
        r.write(&format!("{SIDE}/late.txt"), "x");
        "y"
    });
    let error = out.err(0);
    assert!(error.contains("2 uncommitted files") && error.contains("changed"), "{error}");
    out.at(1, &r, SIDE);
    assert_kept(&r, &["new.txt", "late.txt"]);
}

/// 檔案數相同、內容是別的檔案，也不能沿用先前的核准。
#[test]
fn l4_same_number_of_other_files_is_not_removed() {
    let r = Repos::new();
    let mut chat = start("default", &r);
    r.write(&format!("{SIDE}/new.txt"), "x");
    let (out, _) = chat.turn_asked(vec![discard(), pwd()], |_| {
        std::fs::remove_file(r.path(&format!("{SIDE}/new.txt"))).unwrap();
        r.write(&format!("{SIDE}/other.txt"), "x");
        "y"
    });
    out.err(0);
    out.at(1, &r, SIDE);
    assert_kept(&r, &["other.txt"]);
}

// ---- L2（AC-189-24、25）----

#[test]
fn l2_keep_after_clear() {
    for (args, calls, worktree) in [(vec![], vec![enter("n1")], N1), (vec!["--worktree", "side"], vec![pwd()], SIDE)] {
        let r = Repos::new();
        let mut chat = Chat::start(&r, "proj", &args);
        chat.turn(calls).ok(0);
        chat.clear("/clear");
        let out = chat.turn(vec![pwd(), keep(), pwd(), r.write_call("proj/main.txt")]);
        out.at(0, &r, worktree);
        out.ok(1);
        out.at(2, &r, "proj");
        out.ok(3);
        assert!(r.exists(worktree) && r.exists("proj/main.txt"));
    }
}

#[test]
fn l2_remove_after_clear_is_refused_for_a_path() {
    let r = Repos::new();
    let mut chat = Chat::start(&r, "proj", &[]);
    chat.turn(vec![enter_path(".claude/worktrees/w1")]).ok(0);
    chat.clear("/clear");
    let out = chat.turn(vec![exit(), pwd(), keep(), pwd()]);
    out.err(0);
    out.at(1, &r, &format!("{WT}/w1"));
    out.ok(2);
    out.at(3, &r, "proj");
    r.assert_worktrees_intact("path");
}

/// 新會話以 `keep` 離開後，舊會話仍可移除。
#[test]
fn l2_old_session_can_remove_after_the_new_one_kept() {
    let r = Repos::new();
    let mut chat = Chat::start(&r, "proj", &["--session-id", X]);
    chat.turn(vec![enter("n1")]).ok(0);
    chat.clear("/clear");
    chat.turn(vec![keep()]).ok(0);
    assert!(r.exists(N1));
    chat.resume(X);
    let out = chat.turn(vec![exit(), pwd()]);
    out.ok(0);
    out.at(1, &r, "proj");
    assert!(!r.exists(N1) && !r.has_branch("worktree-n1"));
    r.assert_worktrees_intact("恢復舊會話");
}
