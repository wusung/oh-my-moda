//! REQ-285 AC-285-06／07：Ctrl-C 與 Ctrl-D。
#![cfg(unix)]

mod req285_pty;
use req285_pty::*;
use std::time::{Duration, Instant};

const CTRL_C_HINT: &str = "Press Ctrl-C again to exit";
const CTRL_D_HINT: &str = "Press Ctrl-D again to exit";

/// AC-285-06：閒置有內容 Ctrl-C 清空（之後 Enter 不送出）；空輸入兩次 Ctrl-C 結束、exit 0。
#[test]
fn req285_ac06_idle_ctrl_c_clears_then_double_exits() {
    let (url, bodies) = start_mock(Duration::ZERO);
    let mut s = PtySession::spawn("ac06a", &["--interactive"], Some(&url), &[]);
    s.wait_prompt();
    s.write_all(b"abc");
    assert!(s.wait_for("abc", WAIT));
    s.write_all(b"\x03");
    s.write_all(b"\r");
    // 以下一個實際請求作為同步點：清空後的 Enter 不得產生請求。
    s.write_all(b"zz\r");
    assert!(s.wait_for(ANSWER, WAIT), "output: {:?}", s.text());
    {
        let b = bodies.lock().unwrap();
        assert_eq!(b.len(), 1, "cleared input must not be submitted: {b:?}");
        assert!(b[0].contains("zz") && !b[0].contains("abc"), "body: {}", b[0]);
    }
    s.write_all(b"\x03");
    assert!(s.wait_for(CTRL_C_HINT, WAIT), "first Ctrl-C on empty input shows a hint: {:?}", s.text());
    assert!(s.alive(), "first Ctrl-C must not exit");
    s.write_all(b"\x03");
    assert_eq!(s.finish().0, Exit::Code(0));
}

/// AC-285-06：模型回應中 Ctrl-C → 該回合中斷、回到提示，session 繼續。
#[test]
fn req285_ac06_ctrl_c_interrupts_running_turn() {
    let (url, bodies) = start_mock(Duration::from_secs(20));
    let mut s = PtySession::spawn("ac06b", &["--interactive"], Some(&url), &[]);
    s.wait_prompt();
    s.write_all(b"slow question\r");
    assert!(wait_bodies(&bodies, 1, WAIT), "request never arrived");
    let start = Instant::now();
    s.write_all(b"\x03");
    assert!(s.wait_for("Interrupted.", Duration::from_secs(5)), "turn must be interrupted: {:?}", s.text());
    assert!(start.elapsed() < Duration::from_secs(10), "interrupt must not wait for the response");
    assert!(!s.text().contains(ANSWER));
    // 回到提示：輸入仍逐鍵回顯，/exit 正常結束。
    s.write_all(b"/ex");
    assert!(s.wait_for("/ex", WAIT));
    s.write_all(b"it\r");
    assert_eq!(s.finish().0, Exit::Code(0));
}

/// AC-285-07：空輸入 Ctrl-D 一次顯示提示不結束；800 ms 內再按結束、exit 0。
#[test]
fn req285_ac07_ctrl_d_twice_within_window_exits() {
    let mut s = PtySession::spawn("ac07a", &["--interactive"], None, &[]);
    s.wait_prompt();
    s.write_all(b"\x04");
    assert!(s.wait_for(CTRL_D_HINT, WAIT), "first Ctrl-D shows a hint: {:?}", s.text());
    assert!(s.alive(), "first Ctrl-D must not exit");
    s.write_all(b"\x04");
    assert_eq!(s.finish().0, Exit::Code(0));
}

/// AC-285-07：兩次 Ctrl-D 間隔超過 800 ms → 只再顯示一次提示，不結束。
#[test]
fn req285_ac07_ctrl_d_after_window_only_hints_again() {
    let mut s = PtySession::spawn("ac07b", &["--interactive"], None, &[]);
    s.wait_prompt();
    s.write_all(b"\x04");
    assert!(s.wait_for(CTRL_D_HINT, WAIT));
    // 間隔必須超過 800 ms 時限（受測行為本身以時間定義）。
    std::thread::sleep(Duration::from_millis(1200));
    s.write_all(b"\x04");
    assert!(s.wait_count(CTRL_D_HINT, 2, WAIT), "second hint expected: {:?}", s.text());
    assert!(s.alive(), "Ctrl-D after the window must not exit");
    s.write_all(b"/exit\r");
    assert_eq!(s.finish().0, Exit::Code(0));
}
