use super::*;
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
    }
}

#[test]
fn sanitize_removes_control_characters() {
    assert_eq!(sanitize("a\u{1b}[2Jb\nc\r"), "a[2Jbc");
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
