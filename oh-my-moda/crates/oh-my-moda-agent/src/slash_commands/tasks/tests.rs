use super::*;
use crate::background::jobs::{self, Kind, Outcome, State};
use crate::tool::bash::tasks::{Starter, StopReason};
use std::path::PathBuf;
use std::time::Duration;

fn entry(id: &str, command: &str, status: Status) -> Entry {
    Entry {
        task_id: id.to_string(),
        pgid: 0,
        group_alive: false,
        command: command.to_string(),
        description: None,
        started_at: SystemTime::now(),
        status,
        exit_code: None,
        stop_reason: None,
        output_file: PathBuf::from(format!("/tmp/{id}.out")),
        cwd: PathBuf::from("/tmp"),
        starter: Starter::Main,
        notified: false,
        detached: false,
    }
}

fn job(id: &str, state: State) -> Job {
    Job {
        id: id.to_string(),
        kind: Kind::Agent { agent_type: "test".to_string(), description: "test job".to_string(), tool_use_id: None },
        started_at: SystemTime::now(),
        state,
        outcome: None,
        notified: false,
        starter: Starter::Main,
        detached: false,
    }
}

#[test]
fn sanitize_turns_line_breaks_into_space_and_drops_other_controls() {
    // ESC 刪除；換行與 CR 各成一個空白，前後兩字不黏在一起。
    assert_eq!(sanitize("a\u{1b}[2Jb\nc\rd\te"), "a[2Jb c d e");
}

#[test]
fn details_keep_newlines_but_drop_other_controls() {
    assert_eq!(details_text("echo a\necho\u{1b}[0m b"), "echo a\necho[0m b");
}

#[test]
fn fit_truncates_by_display_width_with_ellipsis() {
    assert_eq!(fit("abcdef", 10), "abcdef");
    assert_eq!(fit("abcdef", 4), "abc…");
    // 中文每字 2 欄：寬 5 欄時只能放 2 字（4 欄）加省略號（1 欄）。
    assert_eq!(fit("中文字元", 5), "中文…");
}

#[test]
fn empty_list_is_one_line_message() {
    assert_eq!(render(Vec::new(), SystemTime::now()), EMPTY);
}

#[test]
fn active_entries_come_first_and_keep_order() {
    let list = vec![
        entry("done", "echo done", Status::Exited),
        entry("run1", "sleep 1", Status::Running),
        entry("stopped", "sleep 2", Status::Stopped),
        entry("run2", "sleep 3", Status::Stopping),
    ];
    let ids: Vec<String> = ordered(list).into_iter().map(|e| e.task_id).collect();
    assert_eq!(ids, ["run1", "run2", "done", "stopped"]);
}

#[test]
fn stopped_line_shows_reason_and_description_falls_back_to_first_line() {
    let mut stopped = entry("s", "echo first\necho second", Status::Stopped);
    stopped.stop_reason = Some(StopReason::User);
    let text = render(vec![stopped], SystemTime::now() + Duration::from_secs(0));
    assert!(text.contains("echo first"), "{text}");
    assert!(!text.contains("second"), "{text}");
    assert!(text.contains("[已停止]"), "{text}");
    assert!(text.contains("使用者要求停止背景任務"), "{text}");
}

#[test]
fn description_control_characters_are_removed_in_render() {
    let mut e = entry("x", "echo", Status::Exited);
    e.description = Some("bad\u{1b}[31mdesc".to_string());
    e.exit_code = Some(3);
    let text = render(vec![e], SystemTime::now());
    assert!(!text.contains('\u{1b}'), "{text:?}");
    assert!(text.contains("bad[31mdesc"), "{text}");
    assert!(text.contains("結束碼 3"), "{text}");
}

#[test]
fn event_item_line_shows_description_event_server_without_controls() {
    let ev = Listed {
        id: "e1".to_string(),
        server: "ci".to_string(),
        event: "build.finished".to_string(),
        description: "main 的建置\n第二行\x1b[2J".to_string(),
    };
    let text = item_line(&Item::Event(ev), SystemTime::now());
    assert_eq!(
        text,
        "[訂閱中] main 的建置 第二行[2J — MCP 事件 build.finished（伺服器 ci）"
    );
    assert!(!text.contains('\u{1b}') && !text.contains('\n'), "{text}");
}

#[test]
fn items_put_running_commands_and_subscriptions_before_ended_commands() {
    let list = vec![
        Item::Command(entry("done", "echo done", Status::Exited)),
        Item::Command(entry("run", "sleep 1", Status::Running)),
        Item::Job(job("j1", State::Running)),
        Item::Event(Listed {
            id: "e1".to_string(),
            server: "ci".to_string(),
            event: "build.finished".to_string(),
            description: "builds of main".to_string(),
        }),
    ];
    let ids: Vec<String> = order_items(list)
        .into_iter()
        .map(|item| match item {
            Item::Command(e) => e.task_id,
            Item::Job(j) => j.id,
            Item::Event(ev) => format!("event:{}", ev.id),
        })
        .collect();
    assert_eq!(ids, ["run", "j1", "event:e1", "done"]);
}

#[test]
fn job_item_line_shows_type_description_state_and_id() {
    let mut j = job("j1", State::Running);
    j.started_at = SystemTime::now() - Duration::from_secs(5);
    let text = item_line(&Item::Job(j), SystemTime::now());
    assert!(text.contains("子代理 test job"), "{text}");
    assert!(text.contains("已執行 5s"), "{text}");
    assert!(text.contains("j1"), "{text}");
}

#[test]
fn job_item_line_shows_stopped_reason() {
    let j = job("j2", State::Stopped(StopReason::User));
    let text = item_line(&Item::Job(j), SystemTime::now());
    assert!(text.contains("已停止"), "{text}");
    assert!(text.contains("使用者要求停止背景任務"), "{text}");
}

#[test]
fn job_item_line_shows_completed() {
    let j = job("j3", State::Completed);
    let text = item_line(&Item::Job(j), SystemTime::now());
    assert!(text.contains("已完成"), "{text}");
}

#[test]
fn job_item_line_sanitizes_control_chars_in_description() {
    let mut j = job("j4", State::Running);
    j.kind = crate::background::jobs::Kind::Agent {
        agent_type: "test".to_string(),
        description: "bad\u{1b}[31mdesc".to_string(),
        tool_use_id: None,
    };
    let text = item_line(&Item::Job(j), SystemTime::now());
    assert!(!text.contains('\u{1b}'), "{text}");
    assert!(text.contains("bad[31mdesc"), "{text}");
}

#[test]
fn job_item_line_sanitizes_control_chars_in_mcp() {
    let j = Job {
        id: "j5".to_string(),
        kind: crate::background::jobs::Kind::Mcp {
            server: "srv\u{1b}[2J".to_string(),
            tool: "tool".to_string(),
        },
        started_at: SystemTime::now(),
        state: State::Running,
        outcome: None,
        notified: false,
        starter: crate::tool::bash::tasks::Starter::Main,
        detached: false,
    };
    let text = item_line(&Item::Job(j), SystemTime::now());
    assert!(!text.contains('\u{1b}'), "{text}");
    assert!(text.contains("srv[2J"), "{text}");
}

#[test]
fn details_job_sanitizes_control_chars_in_result() {
    let mut j = job("j6", State::Completed);
    j.outcome = Some(crate::background::jobs::Outcome::Completed {
        result: "res\u{1b}[0mult".to_string(),
        usage: None,
    });
    let text = details_job(&j);
    assert!(!text.contains('\u{1b}'), "{text}");
    assert!(text.contains("res[0mult"), "{text}");
}

#[test]
fn details_job_sanitizes_control_chars_in_error() {
    let mut j = job("j7", State::Failed);
    j.outcome = Some(crate::background::jobs::Outcome::Failed {
        error: "err\u{1b}[31mor".to_string(),
        partial: None,
    });
    let text = details_job(&j);
    assert!(!text.contains('\u{1b}'), "{text}");
    assert!(text.contains("err[31mor"), "{text}");
}
