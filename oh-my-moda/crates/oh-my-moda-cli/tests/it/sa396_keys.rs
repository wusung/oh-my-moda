//! SA-396（REQ-335）：按鍵表、行尾的 Ctrl+D、以一個字為單位移動。
#![cfg(target_os = "linux")]

use crate::d214_support::stub::Stub;
use crate::d214_support::Term;
use crate::d217_support::Sandbox;
use crate::sa396_support::{input, sent, wait_input, LEFT};
use std::time::Duration;

const SIZE: (u16, u16) = (80, 24);
const HOME: &str = "\x1b[H";

/// 打 `hello world`、按 `keys`、打 `X`，送出的文字應為 `want`。
fn cases() -> Vec<(String, &'static str)> {
    let mut cases: Vec<(String, &'static str)> = vec![(String::new(), "hello worldX")];
    for left in [LEFT, "\x1bOD", "\x02"] {
        cases.push((left.repeat(5), "hello Xworld"));
    }
    for home in [HOME, "\x1b[1~", "\x1bOH", "\x01"] {
        cases.push((home.to_string(), "Xhello world"));
    }
    for right in ["\x1b[C", "\x1bOC", "\x06"] {
        cases.push((format!("{HOME}{right}"), "hXello world"));
    }
    for end in ["\x1b[F", "\x1b[4~", "\x1bOF", "\x05"] {
        cases.push((format!("{HOME}{end}"), "hello worldX"));
    }
    for back in ["\x1bb", "\x1b[1;5D", "\x1b[1;3D"] {
        cases.push((back.to_string(), "hello Xworld"));
    }
    for forward in ["\x1bf", "\x1b[1;5C", "\x1b[1;3C"] {
        cases.push((format!("{HOME}{forward}"), "helloX world"));
    }
    for backspace in ["\x7f", "\x08"] {
        cases.push((backspace.to_string(), "hello worlX"));
    }
    for delete in ["\x04", "\x1b[3~", "\x1b[3;5~"] {
        cases.push((format!("{HOME}{delete}"), "Xello world"));
    }
    for word in ["\x17", "\x1b\x7f", "\x1b[127;5u"] {
        cases.push((word.to_string(), "hello X"));
    }
    cases.push((format!("{HOME}\x1bd"), "X world"));
    cases.push(("\x15".to_string(), "X"));
    for kill in ["\x0b", "\x1b[3;3~"] {
        cases.push((format!("{HOME}{kill}"), "X"));
    }
    cases
}

/// AC-335-01、02、18。
#[test]
fn every_key_edits_the_line() {
    let sb = Sandbox::new();
    let (stub, port) = Stub::start(Vec::new());
    let mut term = Term::start(&sb, port, SIZE, &[]);
    for (n, (keys, want)) in cases().into_iter().enumerate() {
        term.send("hello world");
        wait_input(&term, &["hello world"]);
        term.send(&format!("{keys}X"));
        wait_input(&term, &[want]);
        term.send("\r");
        assert_eq!(sent(&term, &stub, n + 1), want, "{keys:?}");
        term.wait_done(n + 1);
    }
}

/// AC-335-03：有內容時在結尾按 Ctrl+D 不離開；對照：空行按一次會提示。
#[test]
fn ctrl_d_at_the_end_does_nothing() {
    const HINT: &str = "Press Ctrl-D again";
    let sb = Sandbox::new();
    let (_stub, port) = Stub::start(Vec::new());
    let mut term = Term::start(&sb, port, SIZE, &[]);
    term.send("abc");
    wait_input(&term, &["abc"]);
    term.send("\x04\x04");
    std::thread::sleep(Duration::from_millis(300));
    term.send("Z");
    wait_input(&term, &["abcZ"]);
    assert!(!term.screen().all().iter().any(|l| l.contains(HINT)), "{:?}", input(&term.screen()));
    term.send("\x15");
    wait_input(&term, &[""]);
    term.send("\x04");
    term.wait("離開提示", |s| s.all().iter().any(|l| l.contains(HINT)));
}

/// AC-335-08：← 越過一整個字。
#[test]
fn a_cluster_is_one_step() {
    let cases = [
        ("你好嗎", "你好X嗎"),
        ("ae\u{301}", "aXe\u{301}"),
        // 送出時會移除零寬字元（`paste.rs`），所以 ZWJ 不在收到的文字中；X 在整個字之前即可。
        ("a👨\u{200d}👩\u{200d}👧", "aX👨👩👧"),
        ("a👍\u{1f3fd}", "aX👍\u{1f3fd}"),
        ("a❤\u{fe0f}", "aX❤\u{fe0f}"),
        ("🇹🇼🇯🇵", "🇹🇼X🇯🇵"),
    ];
    let sb = Sandbox::new();
    let (stub, port) = Stub::start(Vec::new());
    let mut term = Term::start(&sb, port, SIZE, &[]);
    for (n, (typed, want)) in cases.into_iter().enumerate() {
        term.send(&format!("{typed}{LEFT}X\r"));
        assert_eq!(sent(&term, &stub, n + 1), want);
        term.wait_done(n + 1);
    }
}

/// AC-335-08：全形字的游標欄位；提示符佔兩欄。
#[test]
fn the_cursor_moves_by_cell_width() {
    let sb = Sandbox::new();
    let (_stub, port) = Stub::start(Vec::new());
    let mut term = Term::start(&sb, port, SIZE, &[]);
    term.send("你好嗎");
    term.wait("游標在結尾", |s| s.cursor().1 == 8);
    term.send(LEFT);
    term.wait("游標在嗎之前", |s| s.cursor().1 == 6);
}
