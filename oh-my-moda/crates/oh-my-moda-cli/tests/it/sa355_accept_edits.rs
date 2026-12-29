//! SA-355（REQ-316 FR-316-10、20、23）：核准選單的第 2 項「accept edits」與草稿中的 Shift+Tab。
//!
//! 在 PTY 上執行真正的 ommd（xterm）；模型是 stub。
#![cfg(target_os = "linux")]

use crate::d214_support::screen::Screen;
use crate::d214_support::Term;
use crate::d217_support::stub::{text, Reply, Stub};
use crate::d217_support::Sandbox;
use serde_json::json;
use std::time::Duration;

const SIZE: (u16, u16) = (100, 40);
const ACCEPT: &str = "switch to accept edits for this session (shift+tab)";
const BACK_TAB: &str = "\x1b[Z";

fn has(s: &Screen, text: &str) -> bool {
    s.lines().iter().any(|l| l.contains(text))
}

fn write(id: &str, path: &str) -> serde_json::Value {
    json!({"type": "tool_use", "id": id, "name": "write", "input": {"path": path, "content": "x"}})
}

/// 第一個寫入的選單出現（游標在第 1 項）後才返回。
fn wait_menu(term: &Term) {
    term.wait("核准選單", |s| has(s, "❯ 1.") && has(s, "esc to cancel"));
}

/// 草稿中按 Shift+Tab 不算回答（FR-316-20）；草稿清空後才算（FR-316-19）。
/// 草稿以貼上建立（FR-316-19：貼上的內容全部進草稿）；單獨的 `a` 不是草稿，選單上沒有作用（K3）。
#[test]
fn shift_tab_answers_only_outside_a_draft() {
    let sb = Sandbox::new();
    let (stub, stub_port) = Stub::start(vec![
        Reply::Json(vec![write("w1", "w1.txt")]),
        Reply::Json(vec![text("done1")]),
        Reply::Json(vec![write("w2", "w2.txt")]),
        Reply::Json(vec![text("done2")]),
    ]);
    let mut term = Term::start(&sb, stub_port, SIZE, &[]);
    term.send("go\r");
    wait_menu(&term);
    term.wait("第 2 項", |s| has(s, ACCEPT));
    // 單獨的字母在選單上沒有作用：不成為草稿，也不核准。
    term.send("a");
    std::thread::sleep(Duration::from_millis(300));
    assert!(has(&term.screen(), "❯ 1."), "單獨的 a 不應讓選單消失");
    assert!(!sb.path("proj/w1.txt").exists());
    // 貼上建立草稿：選單的游標消失，提示改為清空或送出。
    term.send("\x1b[200~a\x1b[201~");
    term.wait("草稿", |s| has(s, "Send or clear your message to answer"));
    // 有草稿時：Shift+Tab 只是草稿，檔案沒有寫入。
    term.send(BACK_TAB);
    std::thread::sleep(Duration::from_millis(300));
    assert!(has(&term.screen(), "Send or clear your message to answer"), "草稿提示應仍在");
    assert!(!sb.path("proj/w1.txt").exists(), "草稿中的 Shift+Tab 不得核准");
    // 清空草稿、等 500 ms 後的 Shift+Tab 才算回答（對照組）。
    term.send("\x7f");
    std::thread::sleep(Duration::from_millis(700));
    term.send(BACK_TAB);
    term.wait_done(1);
    assert!(sb.path("proj/w1.txt").exists(), "清空後的 Shift+Tab 應核准並寫入");
    // 切換後的 accept edits 限本次會話：下一個寫入不再詢問。
    term.send("again\r");
    term.wait_done(2);
    assert!(sb.path("proj/w2.txt").exists(), "accept edits 生效");
    assert!(!has(&term.screen(), "❯ 1."), "不應再出現選單");
    assert!(stub.received() >= 4);
}

/// 同一批兩個 Write：第一個選 accept edits，第二個不再詢問。
#[test]
fn same_batch_second_write_is_not_asked_after_accept_edits() {
    let sb = Sandbox::new();
    let (_stub, stub_port) = Stub::start(vec![
        Reply::Json(vec![write("w1", "w1.txt"), write("w2", "w2.txt")]),
        Reply::Json(vec![text("done1")]),
    ]);
    let mut term = Term::start(&sb, stub_port, SIZE, &[]);
    term.send("go\r");
    wait_menu(&term);
    term.send(BACK_TAB);
    term.wait_done(1);
    assert!(sb.path("proj/w1.txt").exists() && sb.path("proj/w2.txt").exists(), "兩個寫入都應執行");
    assert!(!has(&term.screen(), "❯ 1."), "第二個寫入不應詢問");
}

/// 對照組：同一批第一個選 `Yes`，第二個仍詢問。
#[test]
fn same_batch_second_write_still_asks_after_yes() {
    let sb = Sandbox::new();
    let (_stub, stub_port) = Stub::start(vec![
        Reply::Json(vec![write("w1", "w1.txt"), write("w2", "w2.txt")]),
        Reply::Json(vec![text("done1")]),
    ]);
    let mut term = Term::start(&sb, stub_port, SIZE, &[]);
    term.send("go\r");
    wait_menu(&term);
    term.send("1");
    // 先等第一個寫入完成，再等含 w2.txt 的選單，避免比對到還沒消失的第一個選單。
    term.wait("w1.txt 已建立", |_| sb.path("proj/w1.txt").exists());
    term.wait("第二個寫入的選單", |s| s.lines().iter().any(|l| l == " Do you want to create w2.txt?") && has(s, "❯ 1."));
    assert!(!sb.path("proj/w2.txt").exists(), "第二個寫入應等待核准");
    term.send("1");
    term.wait_done(1);
    assert!(sb.path("proj/w2.txt").exists());
}
