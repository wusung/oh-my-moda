//! D-232：中斷列與下一則使用者訊息之間空一列（項目 9）。
#![cfg(target_os = "linux")]

use crate::d214_support::Term;
use crate::d217_support::stub::*;
use crate::d217_support::*;

const SECOND: &str = "第二則訊息";

#[test]
fn interrupted_gap_before_next_message() {
    let events = [vec![message_start()], block(0, &text("第一則回覆"))].concat();
    let sb = Sandbox::new();
    let (stub, port) = Stub::start(vec![Reply::Stall(events)]);
    // `Tui::screen` 會略過空白列，這裡需要看得到空白列的畫面。
    let mut term = Term::start(&sb, port, (100, 30), &[]);
    term.send("go\r");
    stub.request(1);
    term.send(ESC);
    term.wait("中斷列", |s| s.all().iter().any(|l| l.starts_with("Interrupted · ")));
    term.send(&format!("{SECOND}\r"));
    term.wait_done(1);

    let lines = term.screen().all();
    let shown = lines.join("\n");
    let at = lines.iter().position(|l| l.starts_with("Interrupted · ")).unwrap_or_else(|| panic!("沒有中斷列：\n{shown}"));
    assert_eq!(lines[at + 1].trim(), "", "中斷列之後應空一列：\n{shown}");
    assert!(lines[at + 2].starts_with("❯ ") && lines[at + 2].contains(SECOND), "只能空一列：\n{shown}");
}
