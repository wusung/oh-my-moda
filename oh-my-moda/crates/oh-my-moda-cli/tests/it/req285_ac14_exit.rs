//! REQ-285 AC-285-14（例外中的終端還原）：80×9 啟動，以及 80×24 啟動後改為 80×9，
//! 各以 `/exit`、stdin EOF（兩次 Ctrl+D）、SIGTERM 與測試用 panic（`OMMD_TEST_PANIC=2`，第 2 次顯示提示框時 panic）結束
//! → `stty -g` 與啟動前相同，輸出最後一個 `ESC[?2004l` 之後沒有 `ESC[?2004h`。
#![cfg(unix)]

use super::d198_support::{text, Screen, Stub};
use std::process::Command;

const SMALL: (u16, u16) = (80, 9);
const BIG: (u16, u16) = (80, 24);
const DISABLE_PASTE: &[u8] = b"\x1b[?2004l";
const ENABLE_PASTE: &[u8] = b"\x1b[?2004h";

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

fn rfind(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    haystack.windows(needle.len()).rposition(|w| w == needle)
}

fn case(big_then_small: bool, end: End) {
    let stub = Stub::start(vec![text("ok")]);
    let env = if matches!(end, End::Panic) { "OMMD_TEST_PANIC=2" } else { "" };
    // 啟動前的 termios 存到 $HOME/before（shell 的 HOME 即暫存目錄）。
    let start = if big_then_small { BIG } else { SMALL };
    let Some(screen) = Screen::start_full(&stub, start, "", env, "stty -g > \"$HOME/before\"; ") else { return };
    let out = screen.home.path().join("pane-output.bin");
    screen.tmux(&["pipe-pane", "-o", &format!("cat >> '{}'", out.display())]);
    if big_then_small {
        screen.wait_idle("");
        screen.resize(SMALL.0, SMALL.1);
        screen.wait("逐行輸入", |r| r.len() == 9 && !r.iter().any(|l| l.contains("shift+tab")));
    }
    // 一個回合：提示框第 2 次顯示時 panic（End::Panic）。
    screen.typed("go");
    screen.key("Enter");
    stub.release(1);
    assert_eq!(super::d198_support::last_user(&stub.request(1, &screen)), ["go"]);
    // panic 緊接在回合結束之後，訊息會把 `● ok` 推出 9 列的畫面：改為離開後查捲動歷史。
    if !matches!(end, End::Panic) {
        screen.wait("回合結束", |r| r.iter().any(|l| l == "● ok"));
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
    let ctx = format!("{end:?} big_then_small={big_then_small}");
    let history = screen.history();
    assert!(history.iter().any(|l| l == "● ok"), "結束前應完成一個回合：{ctx}\n{}", history.join("\n"));

    let bytes = std::fs::read(&out).unwrap_or_default();
    let last_off = rfind(&bytes, DISABLE_PASTE);
    assert!(last_off.is_some(), "結束時輸出應含 ESC[?2004l：{ctx}");
    assert!(rfind(&bytes, ENABLE_PASTE).is_none_or(|h| h < last_off.unwrap()), "最後的 ESC[?2004l 之後不得再有 ESC[?2004h：{ctx}");

    let tty = screen.tmux(&["display-message", "-p", "#{pane_tty}"]).trim().to_string();
    let now = Command::new("stty").args(["-F", &tty, "-g"]).output().unwrap();
    let before = std::fs::read_to_string(screen.home.path().join("before")).unwrap();
    assert_eq!(String::from_utf8_lossy(&now.stdout).trim(), before.trim(), "termios 應與啟動前相同：{ctx}");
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

#[test]
fn req285_ac14_big_then_small_panic() {
    case(true, End::Panic);
}
