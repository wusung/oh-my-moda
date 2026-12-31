//! REQ-285 AC-285-01／02／04／08（AC-285-11 改寫自 d018_input_echo.rs）。
//! 螢幕斷言以 tmux 畫面為準；AC-08 另以 pty 的 termios 與輸出位元組判定。
#![cfg(unix)]

use super::d198_support::{last_user, text, Screen, Stub};
use std::process::Command;

const SIZE: (u16, u16) = (100, 30);

/// AC-285-01（重定 d018_per_key_echo_visible_before_enter）：逐字輸入 `2+3=?`，Enter 前已顯示；Enter 後請求含 `2+3=?`。
#[test]
fn req285_ac01_per_key_echo_before_enter() {
    let stub = Stub::start(vec![text("ok")]);
    let Some(screen) = Screen::start(&stub, SIZE, "") else { return };
    screen.wait_idle("");
    screen.typed("2+3=?");
    screen.wait_input("2+3=?");
    assert_eq!(stub.count(), 0, "Enter 前不得送出請求");
    screen.key("Enter");
    stub.release(1);
    assert_eq!(last_user(&stub.request(1, &screen)), ["2+3=?"]);
}

/// AC-285-02（重定 d018_backspace_edits_line）：`2+3=?`、Backspace、`!`、Enter → 請求為 `2+3=!`，螢幕提示行顯示 `2+3=!`。
#[test]
fn req285_ac02_backspace_edits_line() {
    let stub = Stub::start(vec![text("ok")]);
    let Some(screen) = Screen::start(&stub, SIZE, "") else { return };
    screen.wait_idle("");
    screen.typed("2+3=?");
    screen.wait_input("2+3=?");
    screen.key("BSpace");
    screen.typed("!");
    screen.wait_input("2+3=!");
    screen.key("Enter");
    stub.release(1);
    assert_eq!(last_user(&stub.request(1, &screen)), ["2+3=!"]);
}

/// AC-285-04（重定 d018_pretyped_input_not_double_echoed）：回應期間輸入 `2+3=?`（不按 Enter）；提示出現後 Enter →
/// 第二次請求含 `2+3=?`，整段畫面中該字串只出現一次。
#[test]
fn req285_ac04_pretyped_input_not_double_echoed() {
    let stub = Stub::start(vec![text("first"), text("second")]);
    let Some(screen) = Screen::start(&stub, SIZE, "") else { return };
    screen.go(&stub);
    screen.typed("2+3=?");
    screen.wait_input("2+3=?");
    stub.release(1);
    screen.wait_idle("2+3=?");
    screen.key("Enter");
    assert_eq!(last_user(&stub.request(2, &screen)), ["2+3=?"]);
    stub.release(2);
    screen.wait_idle("");
    let history = screen.history();
    let shown = history.iter().filter(|l| l.contains("2+3=?")).count();
    assert_eq!(shown, 1, "2+3=? 應只顯示一次：\n{}", history.join("\n"));
}

/// AC-285-08（重定 d018_echo_restored_after_session_exit）：兩次 Ctrl-C 結束後，pty 的 ICANON 與 ECHO 開啟，且輸出最後含 `ESC[?2004l`。
#[test]
fn req285_ac08_ctrl_c_twice_restores_echo_and_icanon() {
    let stub = Stub::start(vec![text("ok")]);
    // 外層 shell 捕捉 INT（不結束），ommd 仍是預設處理。
    let Some(screen) = Screen::start_with_pre(&stub, SIZE, "", "trap : INT; ") else { return };
    let out = screen.home.path().join("pane-output.bin");
    screen.tmux(&["pipe-pane", "-o", &format!("cat >> '{}'", out.display())]);
    screen.wait_idle("");
    screen.key("C-c");
    screen.wait("第一次 Ctrl-C 的提示", |r| r.iter().any(|l| l.contains("Press Ctrl-C again to exit")));
    screen.key("C-c");
    screen.wait("回到 shell", |r| r.iter().any(|l| l == "EXITED"));
    let bytes = std::fs::read(&out).unwrap_or_default();
    assert!(bytes.windows(8).any(|w| w == b"\x1b[?2004l"), "結束時輸出應含 ESC[?2004l");
    let tty = screen.tmux(&["display-message", "-p", "#{pane_tty}"]).trim().to_string();
    let stty = Command::new("stty").args(["-F", &tty, "-a"]).output().unwrap();
    let report = String::from_utf8_lossy(&stty.stdout).into_owned();
    assert!(report.split_whitespace().any(|w| w == "echo"), "ECHO 應開啟：{report}");
    assert!(report.split_whitespace().any(|w| w == "icanon"), "ICANON 應開啟：{report}");
}
