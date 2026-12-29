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
    // 診斷：先確認選單出現；第 2 項的文字由下面的 assert 再查。
    std::thread::sleep(Duration::from_millis(300));
    assert!(has(&term.screen(), "❯ 1."), "menu");
    assert!(has(&term.screen(), ACCEPT), "accept option missing");
    // 有草稿時：Shift+Tab 只是草稿，選單仍在，檔案沒有寫入。
    term.send("a");
    term.wait("草稿", |s| has(s, "Send or clear your message to answer"));
    term.send(BACK_TAB);
    std::thread::sleep(Duration::from_millis(300));
    assert!(has(&term.screen(), "❯ 1.") || has(&term.screen(), "Send or clear"), "選單或草稿應仍在");
    assert!(!sb.ran("w1.txt"), "草稿中的 Shift+Tab 不得核准");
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
