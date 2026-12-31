//! SA-396（AC-335-17）：核准選單附加說明的行編輯，與有草稿時的 Ctrl+D。
#![cfg(target_os = "linux")]

use crate::d214_support::stub::{Reply, Step, Stub};
use crate::d214_support::{flat, Term};
use crate::d217_support::stub::{bash, result};
use crate::d217_support::Sandbox;
use crate::sa396_support::{wait_input, DOWN};
use std::time::Duration;

const SIZE: (u16, u16) = (100, 40);
const YES: &str = "❯ 1. Yes";

fn wait_text(term: &Term, what: &str) {
    let want: String = what.split_whitespace().collect();
    term.wait(what, |s| flat(&s.lines()).contains(&want));
}

#[test]
fn the_amend_field_edits_in_place() {
    let sb = Sandbox::new();
    let (stub, port) = Stub::start(vec![Reply::Stream(vec![Step::Tool(bash("t1", "touch ran"))])]);
    let mut term = Term::start(&sb, port, SIZE, &[]);
    term.send("go\r");
    wait_text(&term, YES);
    term.send(DOWN);
    wait_text(&term, "❯ 2. No");
    term.send("\t");
    wait_text(&term, "enter to submit");
    term.send("keepdrop");
    wait_text(&term, "keepdrop");
    term.send(&format!("\x01{}\x0b", "\x1b[C".repeat(4)));
    std::thread::sleep(Duration::from_millis(300));
    term.send("\r");
    term.wait("第 2 個請求", |_| stub.requests().len() >= 2);
    let said = result(&stub.requests()[1], "t1");
    assert!(said.contains("keep") && !said.contains("drop"), "{said}");
    assert!(!sb.ran("ran"));
}

#[test]
fn ctrl_d_clears_a_draft_and_the_menu_answers() {
    let sb = Sandbox::new();
    let steps = vec![Step::Gate, Step::Tool(bash("t1", "touch ran"))];
    let (stub, port) = Stub::start(vec![Reply::Stream(steps)]);
    let mut term = Term::start(&sb, port, SIZE, &[]);
    term.send("go\r");
    term.wait("第 1 個請求", |_| stub.requests().len() == 1);
    term.send("z");
    wait_input(&term, &["z"]);
    stub.release();
    wait_text(&term, "Send or clear your message");
    term.send("\x01\x04");
    wait_text(&term, YES);
    std::thread::sleep(Duration::from_millis(700));
    term.send("1");
    term.wait("執行", |_| sb.ran("ran"));
}
