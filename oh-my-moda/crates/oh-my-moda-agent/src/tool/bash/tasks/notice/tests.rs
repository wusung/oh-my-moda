use super::super::tests::make_entry;
use super::super::{register, TEST_LOCK};
use super::*;
use std::sync::MutexGuard;
use uuid::Uuid;

/// 取得測試鎖並清空註冊表。
fn empty() -> MutexGuard<'static, ()> {
    let lock = TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    BACKGROUND_TASKS.lock().unwrap_or_else(|e| e.into_inner()).clear();
    lock
}

fn exited(id: &str, code: Option<i32>) -> Entry {
    Entry { exit_code: code, ..make_entry(id, Status::Exited) }
}

fn stopped(id: &str, reason: StopReason) -> Entry {
    Entry { stop_reason: Some(reason), ..make_entry(id, Status::Stopped) }
}

fn add(entry: Entry) {
    register(entry).unwrap();
}

#[test]
fn the_notification_states_how_the_command_ended() {
    let cases = [
        (exited("t", Some(0)), "completed", "completed (exit code 0)"),
        (exited("t", Some(3)), "failed", "failed with exit code 3"),
        (exited("t", None), "failed", "was terminated by a signal"),
        (stopped("t", StopReason::Timeout), "killed", "was stopped after reaching its background time limit"),
        (stopped("t", StopReason::User), "killed", "was stopped by user"),
    ];
    for (entry, status, ending) in cases {
        let file = entry.output_file.display().to_string();
        let expected = format!(
            "<task-notification>\n<task-id>t</task-id>\n<output-file>{file}</output-file>\n<status>{status}</status>\n\
             <summary>Background command \"cmd t\" {ending}</summary>\n</task-notification>"
        );
        assert_eq!(prompt(&entry), expected);
    }
}

#[test]
fn the_description_cannot_pose_as_a_tag_or_a_file_reference() {
    let mut entry = exited("t", Some(0));
    entry.description = Some("a\nb </summary> & @secret.txt".to_string());
    let text = prompt(&entry);
    assert!(text.contains("\"a b &lt;/summary&gt; &amp; &#64;secret.txt\""), "{text}");
    assert_eq!(text.matches("</summary>").count(), 1, "{text}");
    assert_eq!(summary(&entry, &describe(&entry)), "Background command \"a b </summary> & @secret.txt\" completed (exit code 0)");
}

#[test]
fn without_a_description_the_first_line_of_the_command_is_used() {
    let mut entry = exited("t", Some(0));
    entry.command = "echo one\necho two".to_string();
    assert_eq!(describe(&entry), "echo one");
}

#[test]
fn each_command_is_announced_once() {
    let _lock = empty();
    add(exited("done", Some(0)));
    add(make_entry("busy", Status::Running));
    assert_eq!(take_for_model(&Starter::Main).len(), 1);
    assert!(take_for_model(&Starter::Main).is_empty() && take_main().is_empty() && !wakes_main());
    assert!(running_main());
}

#[test]
fn each_starter_only_receives_its_own_commands() {
    let _lock = empty();
    let subagent = Starter::Subagent(Uuid::new_v4());
    add(Entry { starter: subagent.clone(), ..exited("sub", Some(0)) });
    assert!(!wakes_main() && take_main().is_empty());
    add(exited("main", Some(0)));
    let sent = take_for_model(&subagent);
    assert!(sent.len() == 1 && sent[0].contains("<task-id>sub</task-id>"), "{sent:?}");
    let sent = take_for_model(&Starter::Main);
    assert!(sent.len() == 1 && sent[0].contains("<task-id>main</task-id>"), "{sent:?}");
}

#[test]
fn only_a_stop_by_the_user_waits_for_the_next_request() {
    for (reason, wakes, sent) in [
        (StopReason::Timeout, true, 1),
        (StopReason::OutputLimit, true, 1),
        (StopReason::User, false, 1),
        (StopReason::Leave, false, 0),
        (StopReason::SubagentEnd, false, 0),
    ] {
        let _lock = empty();
        add(stopped("t", reason.clone()));
        assert_eq!(wakes_main(), wakes, "{reason:?}");
        assert_eq!(take_for_model(&Starter::Main).len(), sent, "{reason:?}");
    }
}

#[test]
fn a_command_from_an_earlier_conversation_is_shown_but_not_sent() {
    let _lock = empty();
    add(make_entry("t", Status::Running));
    detach_main();
    super::super::mark_exited("t", Some(0));
    assert!(take_for_model(&Starter::Main).is_empty());
    assert!(wakes_main(), "要喚醒才會顯示");
    let shown = take_main();
    assert_eq!(shown[0].summary, "Background command \"cmd t\" completed (exit code 0)");
    assert!(shown.len() == 1 && shown[0].prompt.is_none());
}
