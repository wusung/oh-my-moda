//! SA-396（REQ-335）：短貼上逐字編輯、長貼上整塊，以及打出的佔位符。
#![cfg(target_os = "linux")]

use crate::d214_support::stub::Stub;
use crate::d214_support::Term;
use crate::d217_support::Sandbox;
use crate::sa396_support::{input, sent, wait_done, wait_input, LEFT, UP};
use std::sync::Arc;

const SIZE: (u16, u16) = (80, 24);

fn start(sb: &Sandbox) -> (Term, Arc<Stub>) {
    let (stub, port) = Stub::start(Vec::new());
    (Term::start(sb, port, SIZE, &[]), stub)
}

fn paste(text: &str) -> String {
    format!("\x1b[200~{text}\x1b[201~")
}

fn twelve_lines() -> String {
    (1..=12).map(|i| format!("l{i}")).collect::<Vec<_>>().join("\n")
}

/// 貼上 12 行，回傳輸入列顯示的佔位符。
fn paste_long(term: &mut Term) -> String {
    term.send(&paste(&twelve_lines()));
    term.wait("佔位符", |s| input(s).first().is_some_and(|l| l.ends_with("+12 lines]")));
    input(&term.screen())[0].clone()
}

/// AC-335-11、12：長貼上是一整塊：← 跨過、Backspace 整塊刪除、送出全文。
#[test]
fn a_long_paste_is_one_block() {
    let sb = Sandbox::new();
    let (mut term, stub) = start(&sb);
    paste_long(&mut term);
    term.send(&format!("b{LEFT}{LEFT}X\r"));
    let text = sent(&term, &stub, 1);
    assert!(text.starts_with('X') && text.contains("l1\nl2") && text.ends_with("l12b"), "{text:?}");
    wait_done(&term, 1);
    paste_long(&mut term);
    term.send(&format!("b{LEFT}\x7f"));
    wait_input(&term, &["b"]);
    term.send("X\r");
    assert_eq!(sent(&term, &stub, 2), "Xb");
}

/// AC-335-12：兩行的貼上可逐字編輯；含 `/exit` 的貼上送出時仍是一則。
#[test]
fn a_short_paste_edits_by_character_and_stays_one_message() {
    let sb = Sandbox::new();
    let (mut term, stub) = start(&sb);
    term.send(&paste("a\n/exit"));
    wait_input(&term, &["a", "/exit"]);
    term.send(&format!("{UP}\x05Z\x7fQ"));
    wait_input(&term, &["aQ", "/exit"]);
    term.send("\r");
    assert_eq!(sent(&term, &stub, 1), "aQ\n/exit");
    wait_done(&term, 1);
    term.send("still here\r");
    assert_eq!(sent(&term, &stub, 2), "still here");
}

/// 對照：逐行打 `a`、Enter、`/exit`、Enter 時行程結束。
#[test]
fn typed_exit_ends_the_process() {
    let sb = Sandbox::new();
    let (mut term, stub) = start(&sb);
    term.send("a\r");
    sent(&term, &stub, 1);
    wait_done(&term, 1);
    term.send("/exit\r");
    let stat = format!("/proc/{}/stat", term.pid());
    term.wait("行程結束", |_| std::fs::read_to_string(&stat).is_ok_and(|s| s.contains(") Z ")));
}

/// AC-335-10：打出的佔位符是一般文字；同一會話中真正的貼上收到全文。
#[test]
fn a_typed_placeholder_is_literal() {
    let sb = Sandbox::new();
    let (mut term, stub) = start(&sb);
    let placeholder = paste_long(&mut term);
    term.send("\r");
    assert_eq!(sent(&term, &stub, 1), twelve_lines());
    wait_done(&term, 1);
    term.send(&format!("{placeholder}\r"));
    assert_eq!(sent(&term, &stub, 2), placeholder);
}
