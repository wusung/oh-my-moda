//! D-232：中斷列與下一則使用者訊息之間空一列（項目 9）。
//!
//! 一律以 stub 收到的「下一個請求」判定，不看內部狀態。
#![cfg(target_os = "linux")]

use crate::d217_support::stub::*;
use crate::d217_support::*;

const AUTO: &[&str] = &["--permission-prompts", "auto"];
const SECOND: &str = "第二則訊息";

/// 移除 ANSI 逃逸序列，方便逐行檢查畫面。
fn strip_ansi(s: &str) -> String {
    let mut out = String::new();
    let mut bytes = s.bytes().peekable();
    while let Some(b) = bytes.next() {
        if b != b'\x1b' {
            out.push(b as char);
            continue;
        }
        // CSI `\x1b[...` 或 OSC `\x1b]...\x07` / `\x1b\`。
        match bytes.next() {
            Some(b'[') => {
                while let Some(&c) = bytes.peek() {
                    bytes.next();
                    if c >= b'@' && c <= b'~' {
                        break;
                    }
                }
            }
            Some(b']') => {
                while let Some(&c) = bytes.peek() {
                    bytes.next();
                    if c == b'\x07' || (c == b'\x1b' && bytes.next() == Some(b'\\')) {
                        break;
                    }
                }
            }
            _ => {}
        }
    }
    out
}

#[test]
fn interrupted_gap_before_next_message() {
    let events = [vec![message_start()], block(0, &text("第一則回覆"))].concat();
    let sb = Sandbox::new();
    let (stub, port) = Stub::start(vec![Reply::Stall(events)]);
    let mut tui = Tui::start(&sb, port, BAR, AUTO);
    tui.send("go\r");
    stub.request(1);
    tui.send(ESC);
    tui.wait_interrupted(1);
    tui.send(&format!("{SECOND}\r"));
    tui.wait_count("END", 1);

    // 畫面上，中斷列與下一則使用者訊息之間應空一列，再是 `❯ ` 提示。
    let raw = strip_ansi(&tui.raw());
    let lines: Vec<&str> = raw.lines().collect();
    let idx = lines
        .iter()
        .rposition(|l| l.contains("Interrupted · "))
        .expect("中斷列未出現：{raw:?}");
    assert!(
        lines[idx + 1].trim().is_empty(),
        "中斷列之後應空一列：\n{raw}"
    );
    assert!(
        lines[idx + 2].starts_with("❯ ") && lines[idx + 2].contains(SECOND),
        "下一列應以 `❯ ` 開頭並含第二則訊息：\n{raw}"
    );
}
