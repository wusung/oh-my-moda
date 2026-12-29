//! REQ-285 AC-285-14（例外中的終端還原）：80×9 啟動，以及 80×24 啟動後改為 80×9，
//! 各以 `/exit`、stdin EOF（兩次 Ctrl+D）、SIGTERM 與測試用 panic 結束 → termios 與啟動前相同，輸出最後含 `ESC[?2004l`。
//! 註：panic 只能在啟動時注入（環境變數），因此「80×24 啟動後改為 80×9 再 panic」未覆蓋；見 Reply。
#![cfg(unix)]

use super::d198_support::{text, Screen, Stub};
use std::process::Command;

const SMALL: (u16, u16) = (80, 9);
const BIG: (u16, u16) = (80, 24);
const DISABLE_PASTE: &[u8] = b"\x1b[?2004l";

#[derive(Clone, Copy, Debug)]
enum End {
    Exit,
    Eof,
    Sigterm,
    Panic,
}

/// `/proc/<pid>/stat` 的 ppid。
fn parent_of(pid: i32) -> Option<i32> {
    let stat = std::fs::read_to_string(format!("/proc/{pid}/stat")).ok()?;
    stat.rsplit_once(')')?.1.split_whitespace().nth(1)?.parse().ok()
}

/// 找出 pane 之下的 ommd 行程（cmdline 第一個參數以 `ommd` 結尾）。
fn ommd_pid(screen: &Screen) -> i32 {
    let root: i32 = screen.tmux(&["display-message", "-p", "#{pane_pid}"]).trim().parse().unwrap();
    for entry in std::fs::read_dir("/proc").unwrap().flatten() {
        let Some(pid) = entry.file_name().to_str().and_then(|s| s.parse::<i32>().ok()) else { continue };
        let Ok(cmd) = std::fs::read(format!("/proc/{pid}/cmdline")) else { continue };
        let first = cmd.split(|b| *b == 0).next().unwrap_or_default();
        if !first.ends_with(b"ommd") || !cmd.windows(13).any(|w| w == b"--interactive") {
            continue;
        }
        let (mut p, mut hops) = (pid, 0);
        while p > 1 && hops < 32 {
            if p == root {
                return pid;
            }
            p = match parent_of(p) {
                Some(next) => next,
                None => break,
            };
            hops += 1;
        }
    }
    panic!("找不到 pane 之下的 ommd 行程");
}

/// pane 的 tty 目前的 termios。
fn termios(screen: &Screen) -> libc::termios {
    let tty = screen.tmux(&["display-message", "-p", "#{pane_tty}"]).trim().to_string();
    let path = std::ffi::CString::new(tty).unwrap();
    // SAFETY: 只讀取 termios，fd 於回傳前關閉。
    unsafe {
        let fd = libc::open(path.as_ptr(), libc::O_RDONLY | libc::O_NOCTTY | libc::O_NONBLOCK);
        assert!(fd >= 0, "無法開啟 pane tty");
        let mut t: libc::termios = std::mem::zeroed();
        assert_eq!(libc::tcgetattr(fd, &mut t), 0);
        libc::close(fd);
        t
    }
}

fn case(big_then_small: bool, end: End) {
    let stub = Stub::start(vec![text("ok")]);
    let env = if matches!(end, End::Panic) { "OMMD_TEST_PANIC=1" } else { "" };
    let start = if big_then_small { BIG } else { SMALL };
    let Some(screen) = Screen::start_with_env(&stub, start, "", env) else { return };
    let out = screen.home.path().join("pane-output.bin");
    screen.tmux(&["pipe-pane", "-o", &format!("cat >> '{}'", out.display())]);
    if big_then_small {
        screen.wait_idle("");
        screen.resize(SMALL.0, SMALL.1);
        screen.wait("逐行輸入", |r| r.len() == 9 && !r.iter().any(|l| l.contains("shift+tab")));
    }
    match end {
        End::Exit => {
            screen.typed("/exit");
            screen.key("Enter");
        }
        End::Eof => {
            screen.key("C-d");
            screen.key("C-d");
        }
        End::Sigterm => {
            let pid = ommd_pid(&screen);
            let status = Command::new("kill").args(["-TERM", &pid.to_string()]).status().unwrap();
            assert!(status.success(), "kill -TERM 失敗");
        }
        End::Panic => {}
    }
    screen.wait("回到 shell", |r| r.iter().any(|l| l == "EXITED"));
    let bytes = std::fs::read(&out).unwrap_or_default();
    let before_shell = bytes.windows(DISABLE_PASTE.len()).rposition(|w| w == DISABLE_PASTE);
    assert!(before_shell.is_some(), "{end:?} 結束時輸出應含 ESC[?2004l（big_then_small={big_then_small}）");
    let t = termios(&screen);
    let (l, i) = (t.c_lflag, t.c_iflag);
    let ctx = format!("{end:?} big_then_small={big_then_small}");
    assert!(l & libc::ECHO != 0 && l & libc::ICANON != 0 && l & libc::ISIG != 0, "termios c_lflag 應與啟動前相同：{ctx}");
    assert!(i & libc::ICRNL != 0, "termios c_iflag 應與啟動前相同：{ctx}");
}

#[test]
fn req285_ac14_small_exit_command() {
    case(false, End::Exit);
}

#[test]
fn req285_ac14_small_eof() {
    case(false, End::Eof);
}

#[test]
fn req285_ac14_small_sigterm() {
    case(false, End::Sigterm);
}

#[test]
fn req285_ac14_small_panic() {
    case(false, End::Panic);
}

#[test]
fn req285_ac14_big_then_small_exit_command() {
    case(true, End::Exit);
}

#[test]
fn req285_ac14_big_then_small_eof() {
    case(true, End::Eof);
}

#[test]
fn req285_ac14_big_then_small_sigterm() {
    case(true, End::Sigterm);
}
