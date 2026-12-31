//! D-443（REQ-407）：游標在 `No` 時按 Shift+Tab 不得核准、不得切模式。
//!
//! 在 PTY 上執行真正的 ommd；以檔案是否存在判定。
#![cfg(target_os = "linux")]

use crate::d214_support::screen::Screen;
use crate::d214_support::Term;
use crate::d217_support::stub::{Reply, Stub, text};
use crate::d217_support::{Sandbox, ESC};
use serde_json::{Value, json};
use std::time::Duration;

const BACK_TAB: &str = "\x1b[Z";

fn has(s: &Screen, text: &str) -> bool {
    s.lines().iter().any(|l| l.contains(text))
}

fn write(id: &str, path: &str) -> Value {
    json!({"type": "tool_use", "id": id, "name": "write", "input": {"path": path, "content": "x"}})
}

fn wait_cursor(term: &Term, row: &str) {
    term.wait(row, |s| has(s, row) && has(s, "esc to cancel"));
}

#[test]
fn d443_shift_tab_on_no_approves_nothing() {
    let sb = Sandbox::new();
    let (stub, port) = Stub::start(vec![
        Reply::Json(vec![write("w1", "w1.txt")]),
        Reply::Json(vec![write("w2", "w2.txt")]),
        Reply::Json(vec![text("done")]),
    ]);
    let mut term = Term::start(&sb, port, (100, 40), &[]);
    term.send("go\r");
    wait_cursor(&term, "❯ 1. Yes");
    for row in ["❯ 2. Yes, and switch", "❯ 3. No"] {
        term.send("\x1b[B");
        wait_cursor(&term, row);
    }
    term.send(BACK_TAB);
    std::thread::sleep(Duration::from_millis(500));
    assert!(has(&term.screen(), "❯ 3. No"), "選單應仍在");
    assert!(!sb.ran("w1.txt") && stub.received() == 1, "不得核准");
    term.send(ESC);
    term.wait("中斷", |s| s.all().iter().any(|l| l.contains("Interrupted")));
    assert!(!sb.ran("w1.txt"));
    // 模式沒有切換：下一個寫入照樣詢問。對照：游標在 `Yes` 時 Shift+Tab 核准並寫入。
    term.send("again\r");
    wait_cursor(&term, "❯ 1. Yes");
    assert!(!sb.ran("w2.txt"), "accept edits 不應生效");
    term.send(BACK_TAB);
    term.wait("寫入", |_| sb.ran("w2.txt"));
}
