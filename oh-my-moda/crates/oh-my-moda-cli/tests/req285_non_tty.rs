//! REQ-285 AC-285-10：非 TTY stdin 與 `-p` 不進 raw（不輸出 `ESC[?2004h`、不改 termios）；
//! D-020 非 TTY 無效 UTF-8 仍為明確錯誤 exit 1（另見 d020_invalid_utf8.rs）。
#![cfg(unix)]

mod req285_pty;
use req285_pty::*;
use std::io::Write;
use std::process::{Command, Stdio};
use std::time::Duration;

fn piped(args: &[&str], url: Option<&str>, input: &[u8]) -> std::process::Output {
    let home = tempfile::tempdir().unwrap();
    let mut cmd = Command::new(BIN);
    cmd.args(args)
        .env_clear()
        .env("HOME", home.path())
        .env("OMMD_SESSIONS_DIR", home.path().join("sessions"))
        .env("OMMD_AUTH_TOKEN", random_key())
        .env("OMMD_MODEL", "moda") // D-064：不再有隱含預設模型
        .env("NO_COLOR", "1")
        .env("PATH", std::env::var("PATH").unwrap_or_default())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    if let Some(u) = url {
        cmd.env("OMMD_BASE_URL", u);
    }
    let mut child = cmd.spawn().expect("spawn ommd");
    child.stdin.take().unwrap().write_all(input).unwrap();
    child.wait_with_output().unwrap()
}

/// `printf '2+3=?\n' | ommd`：行為與現行相同（無 prompt 參數＋非 TTY stdin → 明確提示、
/// exit 2，不送請求），不出現 bracketed paste 開關。
#[test]
fn req285_ac10_piped_stdin_no_raw() {
    let (url, bodies) = start_mock(Duration::ZERO);
    let out = piped(&[], Some(&url), b"2+3=?\n");
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert_eq!(out.status.code(), Some(2), "stderr: {stderr}");
    assert!(stderr.contains("stdin is not a terminal"), "stderr: {stderr}");
    assert!(bodies.lock().unwrap().is_empty());
    assert!(!out.stdout.windows(8).any(|w| w == b"\x1b[?2004h"), "no bracketed paste on non-TTY");
}

/// `--interactive` 搭配管線：逐行讀取不變，不出現 bracketed paste 開關。
#[test]
fn req285_ac10_piped_interactive_no_raw() {
    let (url, bodies) = start_mock(Duration::ZERO);
    let out = piped(&["--interactive"], Some(&url), b"2+3=?\n/exit\n");
    assert_eq!(out.status.code(), Some(0), "stderr: {}", String::from_utf8_lossy(&out.stderr));
    assert_eq!(bodies.lock().unwrap().len(), 1);
    assert!(!out.stdout.windows(8).any(|w| w == b"\x1b[?2004h"));
}

/// D-020：非 TTY 無效 UTF-8 仍為明確錯誤、exit 1。
#[test]
fn req285_ac10_piped_invalid_utf8_still_exits_1() {
    let out = piped(&["--interactive"], None, b"\xff\xfe\n");
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert_eq!(out.status.code(), Some(1), "stderr: {stderr}");
    assert!(stderr.contains("valid UTF-8"), "stderr: {stderr}");
}

/// `ommd -p '2+3=?'` 在 TTY 上：不進 raw、不輸出 `ESC[?2004h`，termios 維持 ICANON＋ECHO。
#[test]
fn req285_ac10_print_mode_on_tty_no_raw() {
    let (url, bodies) = start_mock(Duration::ZERO);
    let mut s = PtySession::spawn("ac10p", &["-p", "2+3=?"], Some(&url), &[]);
    let (exit, out) = s.finish();
    assert_eq!(exit, Exit::Code(0), "output: {:?}", String::from_utf8_lossy(&out));
    assert!(String::from_utf8_lossy(&out).contains(ANSWER));
    assert!(bodies.lock().unwrap()[0].contains("2+3=?"));
    assert!(!out.windows(8).any(|w| w == b"\x1b[?2004h"), "-p must not enable bracketed paste");
    assert_eq!(s.slave_flags(), Some((true, true)), "-p must not change termios");
}
