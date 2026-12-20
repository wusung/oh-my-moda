//! REQ-285 AC-285-01／02／03／09：逐鍵回顯、Backspace、UTF-8 編輯、未支援按鍵不污染。
//! AC-01／02 由 d018_input_echo.rs 的 d018_per_key_echo_visible_before_enter／
//! d018_backspace_edits_line 改寫（不再斷言核心回顯，改驗行編輯器回顯與重建畫面）。
#![cfg(unix)]

mod req285_pty;
use req285_pty::*;
use std::time::Duration;

fn submit_and_answer(tag: &str, keys: &[&[u8]]) -> (Vec<String>, Vec<u8>) {
    let (url, bodies) = start_mock(Duration::ZERO);
    let mut s = PtySession::spawn(tag, &["--interactive"], Some(&url), &[]);
    s.wait_prompt();
    for k in keys {
        s.write_all(k);
    }
    assert!(s.wait_for(ANSWER, WAIT), "model answer never arrived; output: {:?}", s.text());
    s.write_all(b"/exit\r");
    let (exit, out) = s.finish();
    assert_eq!(exit, Exit::Code(0), "output: {:?}", String::from_utf8_lossy(&out));
    let b = bodies.lock().unwrap().clone();
    (b, out)
}

/// AC-285-01：Enter 之前輸出已含逐字回顯；Enter 後端點收到該行。
#[test]
fn req285_ac01_per_key_echo_visible_before_enter() {
    let (url, bodies) = start_mock(Duration::ZERO);
    let mut s = PtySession::spawn("ac01", &["--interactive"], Some(&url), &[]);
    s.wait_prompt();
    for b in b"2+3=?" {
        s.write_all(&[*b]);
    }
    assert!(s.wait_for("2+3=?", WAIT), "typed text must echo before Enter; output: {:?}", s.text());
    assert!(bodies.lock().unwrap().is_empty(), "nothing may be submitted before Enter");
    s.write_all(b"\r");
    assert!(s.wait_for(ANSWER, WAIT), "output: {:?}", s.text());
    assert!(bodies.lock().unwrap()[0].contains("2+3=?"));
    s.write_all(b"/exit\r");
    assert_eq!(s.finish().0, Exit::Code(0));
}

/// AC-285-02：`2+3=?`、Backspace、`!` → 端點收到 `2+3=!`；重建畫面提示行顯示 `> 2+3=!`。
#[test]
fn req285_ac02_backspace_edits_line() {
    let (bodies, out) = submit_and_answer("ac02", &[b"2+3=?", b"\x7f", b"!\r"]);
    assert_eq!(bodies.len(), 1, "exactly one model call");
    assert!(bodies[0].contains("2+3=!") && !bodies[0].contains("2+3=?"), "body: {}", bodies[0]);
    let rows = screen(&out);
    assert!(rows.iter().any(|r| r == "> 2+3=!"), "prompt row must show '> 2+3=!': {rows:#?}");
}

/// AC-285-03：`你好a`、Backspace×2、`嗎` → 端點收到 `你嗎`；無 UTF-8 警告；畫面無殘留。
#[test]
fn req285_ac03_utf8_backspace_whole_chars() {
    let (bodies, out) = submit_and_answer("ac03", &["你好a".as_bytes(), b"\x7f\x7f", "嗎\r".as_bytes()]);
    assert_eq!(bodies.len(), 1);
    assert!(bodies[0].contains("你嗎") && !bodies[0].contains("你好"), "body: {}", bodies[0]);
    let text = String::from_utf8_lossy(&out);
    assert!(!text.contains("not valid UTF-8"), "no UTF-8 warning expected: {text}");
    let rows = screen(&out);
    assert!(rows.iter().any(|r| r == "> 你嗎"), "prompt row must show '> 你嗎': {rows:#?}");
}

/// AC-285-09：`ab`、↑、Tab、Esc、`c`、Enter → 端點收到 `abc`，不含 `[A`、Tab、ESC。
#[test]
fn req285_ac09_unsupported_keys_discarded() {
    let (bodies, _out) = submit_and_answer("ac09", &[b"ab", b"\x1b[A", b"\t", b"\x1b", b"c\r"]);
    assert_eq!(bodies.len(), 1);
    let body = &bodies[0];
    assert!(body.contains("\"abc\""), "body must carry exactly 'abc': {body}");
    assert!(!body.contains("[A") && !body.contains("\\t") && !body.contains("\\u001b"), "body: {body}");
}
