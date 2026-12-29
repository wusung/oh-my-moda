//! SA-347（REQ-310 AC-310-16）：Ctrl+O 查看壓縮摘要全文。
//!
//! 在 PTY 上執行真正的 ommd，模型是本機 stub。
#![cfg(target_os = "linux")]

use crate::d214_support::{flat, idle, is_divider, screen::Screen, Term};
use crate::d217_support::Sandbox;
use crate::sa347_overflow_interactive::Stub;
use std::sync::atomic::Ordering;
use std::sync::Arc;

const SIZE: (u16, u16) = (120, 40);
const CTRL_O: &str = "\x0f";
const TITLE: &str = "Compact summary";
const HINT: &str = "Compacted (ctrl+o to see full summary)";
/// 多行，含改變視窗標題的控制序列。
const SUMMARY: &str = "<summary>FIRST-LINE\n\u{1b}]0;EVIL-TITLE\u{7}SECOND-LINE\nLAST-LINE</summary>";
const NEARLY_FULL: u64 = 96_000;

fn start(sb: &Sandbox, size: (u16, u16), first_usage: u64) -> (Arc<Stub>, Term) {
    let (stub, port) = Stub::start(vec![], vec![]);
    stub.first_usage.store(first_usage, Ordering::SeqCst);
    *stub.summary.lock().unwrap() = Some(SUMMARY);
    let mut term = Term::start(sb, port, size, &[]);
    term.send("first-question\r");
    term.wait_done(1);
    (stub, term)
}

fn squeeze(text: &str) -> String {
    text.split_whitespace().collect()
}

/// `text` 在對話區與捲動紀錄出現幾次。
fn count(screen: &Screen, text: &str) -> usize {
    flat(&screen.all()).matches(&squeeze(text)).count()
}

fn wait_count(term: &Term, text: &str, n: usize) {
    term.wait(&format!("{text} 出現 {n} 次"), |s| idle(s) && count(s, text) == n);
}

fn wait_input(term: &Term, want: &str) {
    term.wait(&format!("輸入列 {want:?}"), |s| {
        let lines = s.lines();
        let top = lines.iter().position(|l| is_divider(l));
        idle(s) && top.is_some_and(|i| lines[i + 1].trim_start_matches('❯').trim() == want)
    });
}

#[test]
fn ctrl_o_shows_the_whole_summary_and_keeps_the_draft() {
    let sb = Sandbox::new();
    let (stub, mut term) = start(&sb, SIZE, 1);
    // 還沒有壓縮：沒有作用，之後的輸入照常。
    term.send(CTRL_O);
    term.send("before");
    wait_input(&term, "before");
    assert_eq!(count(&term.screen(), TITLE), 0);
    term.send("\x15");
    wait_input(&term, "");

    term.send("/compact\r");
    wait_count(&term, HINT, 1);
    assert_eq!(count(&term.screen(), "LAST-LINE"), 0, "按 Ctrl+O 之前不顯示摘要");
    term.send("my-draft");
    wait_input(&term, "my-draft");
    term.send(CTRL_O);
    wait_count(&term, TITLE, 1);
    for line in ["FIRST-LINE", "SECOND-LINE", "LAST-LINE"] {
        assert_eq!(count(&term.screen(), line), 1, "{line}");
    }
    let raw = String::from_utf8_lossy(&term.raw()).into_owned();
    assert!(!raw.contains("EVIL-TITLE"), "摘要內的控制序列不得送到終端");
    wait_input(&term, "my-draft");
    assert_eq!(stub.counts(), (1, 1, 0), "查看摘要不送請求");

    // 草稿可以接著打完並送出。
    term.send("-done\r");
    term.wait_done(2);
    assert!(stub.main_request(2).contains("my-draft-done"));
}

#[test]
fn ctrl_o_after_automatic_compaction_and_after_resuming() {
    let sb = Sandbox::new();
    let (stub, mut term) = start(&sb, SIZE, NEARLY_FULL);
    term.send("second-question\r");
    term.wait_done(2);
    assert_eq!(stub.counts(), (2, 1, 0));
    assert_eq!(count(&term.screen(), "Compacted"), 0, "自動壓縮不留訊息");
    term.send(CTRL_O);
    wait_count(&term, TITLE, 1);
    assert_eq!(count(&term.screen(), "LAST-LINE"), 1);
    drop(term);

    let (_stub, port) = Stub::start(vec![], vec![]);
    let mut term = Term::start(&sb, port, SIZE, &["--continue"]);
    term.wait("提示框", |s| idle(s));
    let shown = count(&term.screen(), TITLE);
    term.send(CTRL_O);
    wait_count(&term, TITLE, shown + 1);
    assert!(count(&term.screen(), "LAST-LINE") >= 1);
}

/// 同一批還有其他文字時是一般輸入：Ctrl+O 略過，文字留下。
#[test]
fn ctrl_o_inside_other_input_is_ignored() {
    let sb = Sandbox::new();
    let (_stub, mut term) = start(&sb, SIZE, 1);
    term.send("/compact\r");
    wait_count(&term, HINT, 1);
    term.send("ab\x0fcd");
    wait_input(&term, "abcd");
    assert_eq!(count(&term.screen(), TITLE), 0);
}
