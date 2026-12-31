//! SA-170（REQ-170）：互動模式結束時印出接續會話的提示。每個「沒有印」都有只差一項的對照。
#![cfg(target_os = "linux")]

use crate::d217_support::stub::{text, Reply, Stub};
use crate::d217_support::{Sandbox, Tui, BAR};
use serde_json::json;
use std::io::Write;
use std::os::unix::process::CommandExt;
use std::process::{Command, Stdio};
use std::sync::Arc;

const HEAD: &str = "Resume this session with:";
const VAR: &str = "CLAUDE_CODE_RESUME_HINT_COMMAND";

fn stub() -> (Arc<Stub>, u16) {
    let reply = |n: usize| Reply::Json(vec![text(&format!("REPLY-{n}"))]);
    Stub::start(vec![reply(1), reply(2), reply(3)])
}

fn command(sb: &Sandbox, port: u16, args: &[&str], envs: &[(&str, &str)]) -> Command {
    let mut cmd = sb.command(port, &[&["--interactive", "--prompt-suggestions", "false"], args].concat());
    cmd.envs(envs.iter().copied());
    cmd
}

/// 結束後的輸出與結束碼。`messages` 之後送出 `leave`。
struct Left {
    raw: String,
    code: Option<i32>,
    requests: usize,
}

impl Left {
    /// 提示的命令與會話 ID；提示必須是最後兩行。
    fn hint(&self) -> Option<(String, String)> {
        let at = self.raw.find(HEAD)?;
        let mut lines = self.raw[at..].trim_end().lines().map(str::trim_end);
        assert_eq!(lines.next(), Some(HEAD), "{}", self.raw);
        let line = lines.next().expect("第二行");
        assert_eq!(lines.next(), None, "提示必須是最後一行：{}", self.raw);
        assert!(!line.contains('\x1b'), "{line:?}");
        let (command, id) = line.split_once(" --resume ")?;
        uuid::Uuid::parse_str(id).expect(line);
        Some((command.to_string(), id.to_string()))
    }
}

fn run(sb: &Sandbox, args: &[&str], envs: &[(&str, &str)], messages: &[&str], leave: &str) -> Left {
    let (stub, port) = stub();
    let mut tui = Tui::spawn(command(sb, port, args, envs), BAR);
    tui.wait_count("❯ ", 1);
    let mut replies = 0;
    for message in messages {
        tui.send(&format!("{message}\r"));
        if message.starts_with('/') {
            std::thread::sleep(std::time::Duration::from_millis(500));
        } else {
            replies += 1;
            tui.wait_count(&format!("REPLY-{replies}"), 1);
        }
    }
    if leave == "\x03\x03" {
        // 一次送兩個，兩個 SIGINT 會被核心合併成一個。
        tui.send("\x03");
        tui.wait_count("Press Ctrl-C again to exit", 1);
        tui.send("\x03");
    } else if leave == "\x04\x04" {
        // 兩個 Ctrl-D 分開送：第一個後立即送第二個（遠小於 800 ms）。
        // 「Press Ctrl-D again to exit」提示在 quick-terminate 路徑不一定會出現，
        // 不等待該提示，避免測試在此卡住。
        tui.send("\x04");
        std::thread::sleep(std::time::Duration::from_millis(100));
        tui.send("\x04");
    } else {
        tui.send(leave);
    }
    // 單行訊息：CI 的摘要只留含 assertion 的行。
    let start = std::time::Instant::now();
    while tui.child.try_wait().unwrap().is_none() {
        let tail: String = tui.raw().chars().rev().take(160).collect::<Vec<_>>().into_iter().rev().collect();
        assert!(start.elapsed().as_secs() < 30, "assertion: {leave:?} 後沒有結束 tail={tail:?}");
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    let code = tui.child.wait().unwrap().code();
    // 讀取執行緒可能還沒收完最後的輸出。
    let mut raw = tui.raw();
    loop {
        std::thread::sleep(std::time::Duration::from_millis(50));
        let next = tui.raw();
        if next == raw {
            break;
        }
        raw = next;
    }
    Left { raw, code, requests: stub.received() }
}

fn session_exists(sb: &Sandbox, id: &str) -> bool {
    std::fs::read_dir(sb.path("sessions"))
        .map(|dir| dir.flatten().any(|e| e.file_name().to_string_lossy().starts_with(id)))
        .unwrap_or(false)
}

#[test]
fn every_way_out_prints_it_unless_the_session_is_not_kept() {
    for leave in ["/exit\r", "/quit\r", "exit\r", "\x04\x04", "\x03\x03"] {
        let sb = Sandbox::new();
        let left = run(&sb, &[], &[], &["hello"], leave);
        let (command, id) = left.hint().unwrap_or_else(|| panic!("{leave:?}：{}", left.raw));
        assert_eq!((command.as_str(), left.code), ("ommd", Some(0)), "{leave:?}");
        assert!(session_exists(&sb, &id), "{leave:?} {id}");

        let sb = Sandbox::new();
        let kept_not = run(&sb, &["--no-session-persistence"], &[], &["hello"], leave);
        assert!(!kept_not.raw.contains("--resume"), "{}", kept_not.raw);
        assert_eq!((kept_not.code, kept_not.requests), (left.code, left.requests), "{leave:?}");
    }
}

#[test]
fn an_empty_session_prints_nothing() {
    for (messages, printed) in [(&[][..], false), (&["hello"][..], true)] {
        let left = run(&Sandbox::new(), &[], &[], messages, "/exit\r");
        assert_eq!(left.raw.contains(HEAD), printed, "{}", left.raw);
    }
}

#[test]
fn the_process_environment_names_the_command() {
    for (value, shown) in [("mytool", "mytool"), ("abc\n", "abc"), ("my tool", "ommd"), ("my;rm", "ommd"), ("a/b", "ommd"), ("", "ommd")] {
        let left = run(&Sandbox::new(), &[], &[(VAR, value)], &["hello"], "/exit\r");
        assert_eq!(left.hint().map(|h| h.0).as_deref(), Some(shown), "{value:?}：{}", left.raw);
        assert_eq!(left.code, Some(0), "{value:?}");
    }
}

#[test]
fn settings_env_cannot_name_the_command() {
    let env = json!({"env": {VAR: "from-settings"}}).to_string();
    for file in ["home/.ommd/settings.json", "proj/.claude/settings.json", "managed.json"] {
        let sb = Sandbox::new();
        std::fs::create_dir_all(sb.path("proj/.claude")).unwrap();
        std::fs::write(sb.path(file), &env).unwrap();
        let left = run(&sb, &[], &[], &["hello"], "/exit\r");
        assert_eq!(left.hint().map(|h| h.0).as_deref(), Some("ommd"), "{file}：{}", left.raw);
    }
}

#[test]
fn the_hint_names_the_session_that_got_the_message() {
    let first = run(&Sandbox::new(), &[], &[], &["hello"], "/exit\r").hint().unwrap().1;
    let id = uuid::Uuid::new_v4().to_string();
    let same = run(&Sandbox::new(), &["--session-id", &id], &[], &["hello"], "/exit\r");
    assert_eq!(same.hint().unwrap().1, id);
    let cleared = run(&Sandbox::new(), &["--session-id", &id], &[], &["hello", "/clear", "again"], "/exit\r");
    let new = cleared.hint().unwrap_or_else(|| panic!("{}", cleared.raw)).1;
    assert!(new != id && new != first, "{new}");
    // 對照：`/clear` 後沒有送訊息，新的會話是空的。
    let empty = run(&Sandbox::new(), &["--session-id", &id], &[], &["hello", "/clear"], "/exit\r");
    assert!(!empty.raw.contains(HEAD), "{}", empty.raw);
}

#[test]
fn print_mode_does_not_print_it() {
    let sb = Sandbox::new();
    let (_stub, port) = stub();
    let out = sb.command(port, &["-p", "hello"]).stdin(Stdio::null()).output().unwrap();
    assert!(out.status.success());
    let all = format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
    assert!(all.contains("REPLY-1") && !all.contains("--resume"), "{all}");
}

/// stdout 關閉時不 panic，結束碼與開著時相同。
#[test]
fn a_closed_stdout_changes_nothing() {
    let outcome = |closed: bool| {
        let sb = Sandbox::new();
        let (_stub, port) = stub();
        let mut cmd = command(&sb, port, &[], &[]);
        cmd.stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped());
        if closed {
            // SAFETY: close 為 async-signal-safe。
            unsafe {
                cmd.pre_exec(|| {
                    libc::close(1);
                    Ok(())
                });
            }
        }
        let mut child = cmd.spawn().unwrap();
        child.stdin.take().unwrap().write_all(b"hello\n/exit\n").unwrap();
        let out = child.wait_with_output().unwrap();
        let stderr = String::from_utf8_lossy(&out.stderr).into_owned();
        assert!(!stderr.contains("panicked"), "{stderr}");
        (out.status.code(), String::from_utf8_lossy(&out.stdout).contains(HEAD))
    };
    let (open, closed) = (outcome(false), outcome(true));
    assert_eq!((open.0, open.1), (Some(0), true));
    assert_eq!((closed.0, closed.1), (Some(0), false));
}
