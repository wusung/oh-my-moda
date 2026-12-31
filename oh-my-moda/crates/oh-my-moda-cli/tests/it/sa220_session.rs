//! SA-220（REQ-219）：`ommd session` 與頂層命令共用實作與儲存；每一步都是獨立行程。
#![cfg(unix)]

use crate::d114_support::pty::Pty;
use crate::d114_support::*;
use std::time::{Duration, Instant};

fn sandbox() -> Sandbox {
    let mut sb = Sandbox::new();
    sb.trust(&["proj"]);
    std::fs::create_dir_all(sb.path("tmp")).unwrap();
    let tmp = sb.path("tmp").display().to_string();
    sb.env("OMMD_TMPDIR", &tmp);
    sb
}

/// `session <args>` 與頂層 `<args>` 的結束碼、stdout、stderr 相同；回傳前者。
#[track_caller]
fn same_as_top_level(sb: &Sandbox, args: &[&str]) -> Run {
    let session = sb.run(&[&["session"], args].concat());
    let top = sb.run(args);
    assert_eq!(
        (session.code, &session.stdout, &session.stderr),
        (top.code, &top.stdout, &top.stderr),
        "{args:?}"
    );
    session
}

/// 歡迎框的下緣（`Model:` 之後的框線）已經印出。
fn welcome_drawn(logs: &str) -> bool {
    logs.split_once("Model: ").is_some_and(|(_, rest)| rest.lines().skip(1).any(|l| l.starts_with(['+', '╰', '└'])))
}

/// 等背景工作階段印完歡迎畫面：`logs` 含歡迎框下緣，且相隔 200 毫秒的兩次內容相同。
/// 否則先後兩個命令可能讀到不同長度的輸出。
#[track_caller]
fn wait_logs_settled(sb: &Sandbox, id: &str) {
    let deadline = Instant::now() + Duration::from_secs(20);
    let mut last = String::new();
    loop {
        let now = sb.run(&["logs", id]).stdout;
        if welcome_drawn(&now) && now == last {
            return;
        }
        assert!(Instant::now() < deadline, "logs 沒有穩定：{now}");
        last = now;
        std::thread::sleep(Duration::from_millis(200));
    }
}

#[test]
fn ac01_list_shows_background_then_stored_sessions() {
    let sb = sandbox();
    let id = sb.background(&[SLOW]);
    let agents = sb.run(&["agents"]);
    let list = sb.run(&["session", "list"]);
    assert_eq!(list.code, Some(0), "{}", list.stderr);
    assert!(agents.stdout.contains(&id), "{}", agents.stdout);
    let stored = list.stdout.strip_prefix(&agents.stdout).unwrap_or_else(|| panic!("{}", list.stdout));
    let conversation = sb.record(&id)["conversation_id"].as_str().unwrap().to_string();
    assert!(stored.starts_with("Stored sessions:") && stored.contains(&conversation), "{stored}");
}

#[test]
fn ac02_attach_shows_the_same_as_top_level() {
    let sb = sandbox();
    let id = sb.background(&[SLOW]);
    wait_logs_settled(&sb, &id);
    let attach = |args: &[&str]| {
        let mut pty = Pty::start(&sb, args);
        pty.wait_text("(Ctrl-C detaches)");
        pty.text()
    };
    assert_eq!(attach(&["session", "attach", &id]), attach(&["attach", &id]));
}

#[test]
fn ac03_logs_matches_and_keeps_the_session_running() {
    let sb = sandbox();
    let id = sb.background(&[SLOW]);
    wait_logs_settled(&sb, &id);
    let r = same_as_top_level(&sb, &["logs", &id]);
    assert_eq!(r.code, Some(0), "{}", r.stderr);
    assert!(alive(sb.pid(&id)));
}

#[test]
fn ac04_stop_and_kill_end_the_process() {
    let sb = sandbox();
    for command in ["stop", "kill"] {
        let id = sb.background(&[SLOW]);
        let pid = sb.pid(&id);
        let r = sb.run(&["session", command, &id]);
        assert_eq!(r.code, Some(0), "{command}: {}", r.stderr);
        wait_for("背景行程結束", || !alive(pid));
        let agents = sb.run(&["agents"]).stdout;
        let line = agents.lines().find(|l| l.contains(&id)).unwrap_or_else(|| panic!("{agents}"));
        assert!(line.contains("Status: stopped"), "{line}");
    }
}

#[test]
fn ac05_rm_removes_the_record_and_keeps_the_conversation() {
    let sb = sandbox();
    let id = sb.background(&[SLOW]);
    let conversation = sb.record(&id)["conversation_id"].as_str().unwrap().to_string();
    assert_eq!(sb.run(&["session", "stop", &id]).code, Some(0));
    let r = sb.run(&["session", "rm", &id]);
    assert_eq!(r.code, Some(0), "{}", r.stderr);
    assert!(!sb.run(&["agents"]).stdout.contains(&id));
    let list = sb.run(&["session", "list"]).stdout;
    assert!(list.starts_with("No background sessions.") && list.contains(&conversation), "{list}");
}

#[test]
fn ac06_respawn_one_session_or_all_running() {
    let sb = sandbox();
    let running = sb.background(&[SLOW]);
    let stopped = sb.background(&[SLOW]);
    assert_eq!(sb.run(&["session", "stop", &stopped]).code, Some(0));

    let pid = sb.pid(&running);
    let r = sb.run(&["session", "respawn", &running]);
    assert_eq!(r.code, Some(0), "{}", r.stderr);
    assert_ne!(sb.pid(&running), pid);

    let (pid, stopped_record) = (sb.pid(&running), sb.record(&stopped));
    let r = sb.run(&["session", "respawn", "--all"]);
    assert_eq!(r.code, Some(0), "{}", r.stderr);
    assert_ne!(sb.pid(&running), pid);
    assert_eq!(sb.record(&stopped), stopped_record);

    assert_eq!(sb.run(&["session", "respawn", "--all", &running]).code, Some(2));
}

#[test]
fn ac07_ac08_removed_commands_exit_2_and_create_nothing() {
    let sb = sandbox();
    let cases: [(&[&str], &str); 2] = [
        (&["create"], "error: 'ommd session create' was removed. Use: ommd --bg \"<prompt>\"\n"),
        (&["respawn-one"], "error: 'ommd session respawn-one' was removed. Use: ommd respawn <id>\n"),
    ];
    for (command, message) in cases {
        for extra in [&[] as &[&str], &["abc"], &["--name", "x"], &["--help"]] {
            let args = [&["session"], command, extra].concat();
            let r = sb.run(&args);
            assert_eq!((r.code, r.stdout.as_str(), r.stderr.as_str()), (Some(2), "", message), "{args:?}");
        }
    }
    assert!(sb.records().is_empty());
}

#[test]
fn ac09_missing_session_errors_match_top_level() {
    let sb = sandbox();
    for command in ["attach", "logs", "stop", "kill", "rm", "respawn"] {
        let r = same_as_top_level(&sb, &[command, "zzz"]);
        assert_eq!(r.code, Some(1), "{command}: {}", r.stderr);
    }
}

#[test]
fn ac10_help_lists_the_seven_commands() {
    let sb = sandbox();
    let r = sb.run(&["session", "--help"]);
    assert_eq!(r.code, Some(0), "{}", r.stderr);
    let mut commands: Vec<&str> = r
        .stdout
        .lines()
        .skip_while(|l| *l != "Commands:")
        .skip(1)
        .take_while(|l| !l.is_empty())
        .filter(|l| l.starts_with("  ") && !l.starts_with("   "))
        .filter_map(|l| l.split_whitespace().next())
        .filter(|c| *c != "help")
        .collect();
    commands.sort_unstable();
    assert_eq!(commands, ["attach", "kill", "list", "logs", "respawn", "rm", "stop"], "{}", r.stdout);
}

#[test]
fn respawn_with_invalid_proxy_keeps_the_old_process() {
    let mut sb = sandbox();
    let id = sb.background(&[SLOW]);
    let pid = sb.pid(&id);
    sb.env("HTTPS_PROXY", "not a url");
    let r = same_as_top_level(&sb, &["respawn", &id]);
    assert_eq!(r.code, Some(1), "{}", r.stderr);
    assert!(alive(pid) && sb.pid(&id) == pid);
}
