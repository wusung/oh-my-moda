//! D-251（REQ-189 FR-189-21，AC-189-24、25）：`/clear` 後的新會話沿用目前的 worktree 狀態。
//!
//! 互動模式 PTY。離開一律指 `action: "remove"`（AC-189-18）；`keep` 另見 `d249_exit_approval.rs`。
#![cfg(unix)]

use crate::d235_support::*;
use crate::d251_support::*;
use crate::d235_support;
use crate::d251_support;

const X: &str = "d2510000-0000-4000-8000-000000000001";
const N1: &str = "proj/.claude/worktrees/worktree-n1";
const SIDE: &str = "proj/.ommd-worktrees/side";
const NOT_ACTIVE: &str = "No active worktree session";

/// 仍在 `worktree` 且隔離有效。
#[track_caller]
fn assert_inside(r: &Repos, chat: &mut Chat, worktree: &str) {
    let out = chat.turn(vec![pwd(), r.write_call(&format!("{WT}/w2/new"))]);
    out.at(0, r, worktree);
    out.denied(1);
    assert!(r.exists(worktree) && !r.exists(&format!("{WT}/w2/new")));
}

/// 離開 `worktree`：回到 `proj`，worktree 已移除，其他 worktree 不變。
#[track_caller]
fn assert_leaves(r: &Repos, chat: &mut Chat, worktree: &str) {
    let out = chat.turn(vec![exit(), pwd()]);
    out.ok(0);
    out.at(1, r, "proj");
    assert!(!r.exists(worktree));
    r.assert_worktrees_intact("離開後");
}

/// 離開失敗：目前目錄仍是 `cwd`，其他 worktree 不變。
#[track_caller]
fn assert_cannot_leave(r: &Repos, chat: &mut Chat, cwd: &str) -> String {
    let out = chat.turn(vec![exit(), pwd()]);
    out.at(1, r, cwd);
    r.path(cwd).metadata().unwrap();
    out.err(0).to_string()
}

/// 以 `name` 進入 n1 的會話 `X`。
#[track_caller]
fn entered(r: &Repos) -> Chat {
    let mut chat = Chat::start(r, "proj", &["--session-id", X]);
    chat.turn(vec![enter("n1")]).ok(0);
    chat
}

// ---- L1、L2（AC-189-24）----

#[test]
fn l1_created_worktree_can_be_left_after_clear() {
    let r = Repos::new();
    let mut chat = entered(&r);
    chat.clear("/clear");
    assert_inside(&r, &mut chat, N1);
    assert_leaves(&r, &mut chat, N1);
}

#[test]
fn l1_worktree_flag_can_be_left_after_clear() {
    let r = Repos::new();
    let mut chat = Chat::start(&r, "proj", &["--session-id", X, "--worktree", "side"]);
    chat.clear("/clear");
    assert_inside(&r, &mut chat, SIDE);
    assert_leaves(&r, &mut chat, SIDE);
}

#[test]
fn l2_worktree_entered_by_path_is_kept() {
    let r = Repos::new();
    let mut chat = Chat::start(&r, "proj", &["--session-id", X]);
    chat.turn(vec![enter_path(".claude/worktrees/w1")]).ok(0);
    chat.clear("/clear");
    assert_inside(&r, &mut chat, &format!("{WT}/w1"));
    let out = chat.turn(vec![keep(), pwd()]);
    out.ok(0);
    out.at(1, &r, "proj");
    r.assert_worktrees_intact("path");
}

// ---- L3、L4、L5（AC-189-24、25）：恢復會話 ----

#[test]
fn l3_new_session_can_leave_after_restart() {
    let r = Repos::new();
    let mut chat = entered(&r);
    chat.clear("/clear");
    let new = new_session(&r, &[X]);
    chat.exit();
    assert_eq!(r.state(&new), r.state(X));

    let mut chat = Chat::start(&r, "proj", &["--resume", &new]);
    assert_leaves(&r, &mut chat, N1);
    assert_eq!(r.state_files(), [format!("{X}.json")], "舊會話的檔案不刪除");
}

#[test]
fn l4_old_session_can_leave_after_resume() {
    let r = Repos::new();
    let mut chat = entered(&r);
    let before = std::fs::read(r.state_file(X)).unwrap();
    chat.clear("/clear");
    assert_eq!(r.state_files().len(), 2);
    assert_eq!(std::fs::read(r.state_file(X)).unwrap(), before);
    chat.resume(X);
    assert_inside(&r, &mut chat, N1);
    assert_leaves(&r, &mut chat, N1);
}

#[test]
fn l5_old_session_reports_the_removed_worktree() {
    let r = Repos::new();
    let mut chat = entered(&r);
    chat.clear("/clear");
    assert_leaves(&r, &mut chat, N1);
    chat.resume(X);
    let error = assert_cannot_leave(&r, &mut chat, "proj");
    assert!(error.contains("no longer exists"), "{error}");
    r.assert_worktrees_intact("恢復舊會話");
}

// ---- L6：別名、連續清除、不保存會話、寫檔失敗 ----

#[test]
fn l6_aliases_keep_the_worktree() {
    for command in ["/reset", "/new"] {
        let r = Repos::new();
        let mut chat = entered(&r);
        chat.clear(command);
        assert_inside(&r, &mut chat, N1);
        assert_leaves(&r, &mut chat, N1);
    }
}

#[test]
fn l6_clearing_twice_keeps_the_worktree() {
    let r = Repos::new();
    let mut chat = entered(&r);
    chat.clear("/clear");
    chat.clear("/clear");
    assert_eq!(r.state_files().len(), 3);
    assert_inside(&r, &mut chat, N1);
    assert_leaves(&r, &mut chat, N1);
}

#[test]
fn l6_without_persistence_nothing_is_written() {
    let r = Repos::new();
    let mut chat = Chat::start(&r, "proj", &["--no-session-persistence"]);
    chat.turn(vec![enter("n1")]).ok(0);
    chat.clear("/clear");
    assert_inside(&r, &mut chat, N1);
    assert_leaves(&r, &mut chat, N1);
    assert!(!r.exists(STATES));
}

/// 新會話的狀態寫不進去：警告在清除畫面之後仍看得到，同一個行程內可以離開。
#[test]
fn l6_failed_write_warns_and_can_still_leave() {
    let r = Repos::new();
    let mut chat = entered(&r);
    std::fs::rename(r.path("home/.local/state/ommd"), r.path("moved")).unwrap();
    r.write("home/.local/state/ommd", "not a directory");
    let screen = chat.clear("/clear");
    let visible = screen.rsplit_once(CLEAR).unwrap().1;
    assert!(visible.contains("Warning: the worktree state was not saved"), "{screen:?}");
    assert_leaves(&r, &mut chat, N1);
}

// ---- L7：對照 ----

#[test]
fn l7_other_new_sessions_cannot_leave() {
    let r = Repos::new();
    let mut chat = entered(&r);
    chat.clear("/clear");
    let new = new_session(&r, &[X]);
    chat.exit();
    let args: [&[&str]; 3] = [&[], &["--resume", X, "--fork-session"], &["--resume", &new, "--fork-session"]];
    for args in args {
        let mut chat = Chat::start(&r, "proj", args);
        let error = assert_cannot_leave(&r, &mut chat, "proj");
        assert!(error.contains(NOT_ACTIVE), "{args:?}：{error}");
        assert!(r.exists(N1), "{args:?}");
        assert_eq!(r.state_files().len(), 2, "{args:?}");
    }
}

/// `/resume`、`/teleport` 到沒有進入過 worktree 的會話：不沿用，也不寫檔。
#[test]
fn l7_switching_to_another_session_does_not_carry() {
    for teleport in [false, true] {
        let r = Repos::new();
        let mut chat = Chat::start(&r, "proj", &["--session-id", X]);
        chat.turn(vec![pwd()]).at(0, &r, "proj");
        chat.clear("/clear");
        chat.turn(vec![enter("n1")]).ok(0);
        if teleport {
            chat.command(&format!("/teleport {X}"), "已傳送至會話");
        } else {
            chat.resume(X);
        }
        let error = assert_cannot_leave(&r, &mut chat, N1);
        assert!(error.contains(NOT_ACTIVE), "{error}");
        assert!(r.exists(N1) && !r.state_file(X).exists());
    }
}

#[test]
fn l7_clear_outside_a_worktree_writes_nothing() {
    let r = Repos::new();
    let mut chat = Chat::start(&r, "proj", &["--session-id", X]);
    chat.clear("/clear");
    chat.turn(vec![pwd()]).at(0, &r, "proj");
    assert!(r.state_files().is_empty());
    // 已經離開的 worktree 也不沿用。
    chat.turn(vec![enter("n1"), exit()]).ok(1);
    chat.clear("/clear");
    let error = assert_cannot_leave(&r, &mut chat, "proj");
    assert!(error.contains(NOT_ACTIVE) && r.state_files().is_empty(), "{error}");
}
