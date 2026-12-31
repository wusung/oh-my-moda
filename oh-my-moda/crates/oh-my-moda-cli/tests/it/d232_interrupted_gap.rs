//! D-232：中斷列與下一則使用者訊息之間空一列（項目 9）。
#![cfg(target_os = "linux")]

use crate::d217_support::stub::*;
use crate::d217_support::*;

const SECOND: &str = "第二則訊息";

#[test]
fn interrupted_gap_before_next_message() {
    let events = [vec![message_start()], block(0, &text("第一則回覆"))].concat();
    let sb = Sandbox::new();
    let (stub, port) = Stub::start(vec![Reply::Stall(events)]);
    let mut tui = Tui::start(&sb, port, BAR, &[]);
    tui.send("go\r");
    stub.request(1);
    tui.send(ESC);
    tui.wait_interrupted(1);
    tui.send(&format!("{SECOND}\r"));
    tui.wait_count("END", 1);

    let screen = tui.screen();
    let lines: Vec<&str> = screen.lines().collect();
    let at = lines.iter().position(|l| l.contains("Interrupted · ")).unwrap_or_else(|| panic!("沒有中斷列：\n{screen}"));
    assert!(lines[at + 1].trim().is_empty(), "中斷列之後應空一列：\n{screen}");
    assert!(lines[at + 2].starts_with("❯ ") && lines[at + 2].contains(SECOND), "只能空一列：\n{screen}");
}
