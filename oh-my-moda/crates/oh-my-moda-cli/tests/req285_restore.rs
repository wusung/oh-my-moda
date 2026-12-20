//! REQ-285 AC-285-08：各種結束方式後 PTY slave 的 ICANON／ECHO 都已還原，
//! 且輸出最後關閉 bracketed paste（`ESC[?2004l`）。
//! (a) 由 d018_input_echo.rs 的 d018_echo_restored_after_session_exit 改寫。
#![cfg(unix)]

mod req285_pty;
use req285_pty::*;

const PASTE_ON: &[u8] = b"\x1b[?2004h";
const PASTE_OFF: &[u8] = b"\x1b[?2004l";

fn last_pos(hay: &[u8], needle: &[u8]) -> Option<usize> {
    hay.windows(needle.len()).rposition(|w| w == needle)
}

/// 結束後：slave 回到 ICANON＋ECHO；最後一個 2004l 在最後一個 2004h 之後。
fn assert_restored(s: &PtySession, out: &[u8]) {
    let flags = s.slave_flags().expect("tcgetattr on pty slave after exit");
    assert_eq!(flags, (true, true), "ICANON and ECHO must be restored after exit");
    let on = last_pos(out, PASTE_ON).expect("bracketed paste was enabled");
    let off = last_pos(out, PASTE_OFF).unwrap_or_else(|| panic!("ESC[?2004l missing: {:?}", String::from_utf8_lossy(out)));
    assert!(off > on, "ESC[?2004l must come after the last ESC[?2004h");
}

fn run(tag: &str, env: &[(&str, &str)], keys: &[u8]) -> (PtySession, Exit, Vec<u8>) {
    let mut s = PtySession::spawn(tag, &["--interactive"], None, env);
    s.wait_prompt();
    assert_eq!(s.slave_flags(), Some((false, false)), "prompt runs in raw mode (ICANON/ECHO off)");
    s.write_all(keys);
    let (exit, out) = s.finish();
    (s, exit, out)
}

/// (a) `/exit`
#[test]
fn req285_ac08a_restored_after_exit_command() {
    let (s, exit, out) = run("ac08a", &[], b"/exit\r");
    assert_eq!(exit, Exit::Code(0));
    assert_restored(&s, &out);
}

/// (b) 兩次 Ctrl-C
#[test]
fn req285_ac08b_restored_after_double_ctrl_c() {
    let (s, exit, out) = run("ac08b", &[], b"\x03\x03");
    assert_eq!(exit, Exit::Code(0));
    assert_restored(&s, &out);
}

/// (c) 兩次 Ctrl-D
#[test]
fn req285_ac08c_restored_after_double_ctrl_d() {
    let (s, exit, out) = run("ac08c", &[], b"\x04\x04");
    assert_eq!(exit, Exit::Code(0));
    assert_restored(&s, &out);
}

/// (d) stdin EOF。raw（非 canonical）下 tty 只有掛斷（關閉 master）才會 EOF；掛斷後
/// slave 的 tcgetattr 一律 EIO，termios 無從檢查（也無終端可還原）。本測試驗證 EOF
/// 路徑本身：子程序忽略 SIGHUP（繼承 SIG_IGN，行編輯器不接管被忽略的訊號），關閉
/// master 後讀鍵執行緒回報 EOF，session 經 SessionGuard 的正常結束路徑（與 (a)～(c)
/// 相同）以 exit 0 結束、不卡住。
#[test]
fn req285_ac08d_stdin_eof_ends_session_cleanly() {
    // SAFETY: 只影響本測試程序與之後 fork 的子程序的 SIGHUP 處置。
    unsafe { libc::signal(libc::SIGHUP, libc::SIG_IGN) };
    let mut s = PtySession::spawn("ac08d", &["--interactive"], None, &[]);
    s.wait_prompt();
    assert_eq!(s.slave_flags(), Some((false, false)), "prompt runs in raw mode");
    // SAFETY: 關閉自己持有的 master fd。
    unsafe { libc::close(s.master) };
    s.master = -1;
    let (exit, _out) = s.finish();
    assert_eq!(exit, Exit::Code(0), "stdin EOF must end the session through the normal exit path");
    assert!(s.slave_flags().is_none(), "hung-up tty: termios is no longer readable (EIO)");
}

/// (e) SIGTERM
#[test]
fn req285_ac08e_restored_after_sigterm() {
    let mut s = PtySession::spawn("ac08e", &["--interactive"], None, &[]);
    s.wait_prompt();
    unsafe { libc::kill(s.pid, libc::SIGTERM) };
    let (exit, out) = s.finish();
    assert_eq!(exit, Exit::Signal(libc::SIGTERM), "dies from SIGTERM after restoring");
    assert_restored(&s, &out);
}

/// (f) panic（測試用環境變數 OMMD_TEST_PANIC_ON_SUBMIT：送出一行即 panic）
#[test]
fn req285_ac08f_restored_after_panic() {
    let (s, exit, out) = run("ac08f", &[("OMMD_TEST_PANIC_ON_SUBMIT", "1")], b"boom\r");
    assert_eq!(exit, Exit::Code(101), "Rust panic exit code; output: {:?}", String::from_utf8_lossy(&out));
    assert_restored(&s, &out);
}
