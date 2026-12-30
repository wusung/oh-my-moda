use super::*;

#[test]
fn take_finished_marks_notified_and_returns_only_unnotified() {
    // 用既有 TEST_LOCK，避免與其他測試並行衝突（tasks/tests.rs 慣例）。
    let _lock = TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    BACKGROUND_TASKS.lock().unwrap_or_else(|e| e.into_inner()).clear();

    register(make_entry("t1", Status::Exited));
    register(make_entry("t2", Status::Stopped));
    register(make_entry("t3", Status::Running)); // 仍在執行，不取
    register(make_entry("t4", Status::Exited));  // 第二次取應為空（已 notified）

    let finished = take_finished(Starter::Main);
    let ids: Vec<&str> = finished.iter().map(|e| e.task_id.as_str()).collect();
    assert_eq!(ids, vec!["t1", "t2"]);

    // 標記為已通知，第二次取應為空
    let finished2 = take_finished(Starter::Main);
    assert!(finished2.is_empty());
}

#[test]
fn take_finished_excludes_subagent_and_detached() {
    let _lock = TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    BACKGROUND_TASKS.lock().unwrap_or_else(|e| e.into_inner()).clear();

    let mut sub = make_entry("sub", Status::Exited);
    sub.starter = Starter::Subagent(Uuid::new_v4());
    register(sub);

    let mut detached = make_entry("detached", Status::Exited);
    detached.detached = true;
    register(detached);

    register(make_entry("main", Status::Exited));

    let finished = take_finished(Starter::Main);
    let ids: Vec<&str> = finished.iter().map(|e| e.task_id.as_str()).collect();
    assert_eq!(ids, vec!["main"]);
}

#[test]
fn has_finished_main_excludes_user_leave_and_detached() {
    let _lock = TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    // User 停止：不喚醒
    let mut user = make_entry("user", Status::Stopped);
    user.stop_reason = Some(StopReason::User);
    register(user);

    // Leave 停止：不喚醒
    let mut leave = make_entry("leave", Status::Stopped);
    leave.stop_reason = Some(StopReason::Leave);
    register(leave);

    // 脫離：不喚醒
    let mut detached = make_entry("detached", Status::Exited);
    detached.detached = true;
    register(detached);

    // 正常結束：喚醒
    register(make_entry("ok", Status::Exited));

    assert!(has_finished_main());
}

#[test]
fn has_finished_main_only_main_starter() {
    let _lock = TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    BACKGROUND_TASKS.lock().unwrap_or_else(|e| e.into_inner()).clear();

    let mut sub = make_entry("sub", Status::Exited);
    sub.starter = Starter::Subagent(Uuid::new_v4());
    register(sub);

    assert!(!has_finished_main());
}

#[test]
fn notification_text_completes_all_statuses() {
    let _lock = TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    BACKGROUND_TASKS.lock().unwrap_or_else(|e| e.into_inner()).clear();

    // Exited code 0
    let entry = make_entry("t1", Status::Exited);
    let text = notification_text(&entry);
    assert!(text.contains("<task-notification>"));
    assert!(text.contains("<task-id>t1</task-id>"));
    assert!(text.contains("<output-file>"));
    assert!(text.contains("<status>completed</status>"));
    assert!(text.contains("completed (exit code 0)"));
    assert!(text.contains("</task-notification>"));

    // Exited code 3
    let mut e2 = make_entry("t2", Status::Exited);
    e2.exit_code = Some(3);
    let text = notification_text(&e2);
    assert!(text.contains("<status>failed</status>"));
    assert!(text.contains("failed with exit code 3"));

    // Exited without code
    let mut e3 = make_entry("t3", Status::Exited);
    e3.exit_code = None;
    let text = notification_text(&e3);
    assert!(text.contains("was terminated by a signal"));

    // Stopped with stop reason
    let mut e4 = make_entry("t4", Status::Stopped);
    e4.stop_reason = Some(StopReason::Timeout);
    let text = notification_text(&e4);
    assert!(text.contains("<status>killed</status>"));
    assert!(text.contains("was stopped after reaching its background time limit"));
}

#[test]
fn notification_text_escapes_description() {
    let _lock = TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    BACKGROUND_TASKS.lock().unwrap_or_else(|e| e.into_inner()).clear();

    let mut entry = make_entry("t1", Status::Exited);
    entry.description = Some("line1\nline2 </summary> & more".to_string());
    let text = notification_text(&entry);
    // 換行變空白，< > & 轉義
    assert!(!text.contains("\n"));
    assert!(text.contains("line1 line2 &lt;/summary&gt; &amp; more"));
    // 描述不得冒充標籤
    assert!(!text.contains("</summary>"));
}

#[test]
fn notification_text_uses_command_first_line_when_no_description() {
    let _lock = TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    BACKGROUND_TASKS.lock().unwrap_or_else(|e| e.into_inner()).clear();

    let mut entry = make_entry("t1", Status::Exited);
    entry.description = None;
    entry.command = "echo hello\nsleep 1".to_string();
    let text = notification_text(&entry);
    assert!(text.contains("echo hello"));
}

#[test]
fn running_main_tracks_running_and_stopping() {
    let _lock = TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    BACKGROUND_TASKS.lock().unwrap_or_else(|e| e.into_inner()).clear();

    assert!(!running_main());
    register(make_entry("t1", Status::Running));
    assert!(running_main());
    register(make_entry("t2", Status::Stopping));
    assert!(running_main());
}

#[test]
fn detached_and_user_leave_do_not_make_has_finished_true_but_timeout_does() {
    let _lock = TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    BACKGROUND_TASKS.lock().unwrap_or_else(|e| e.into_inner()).clear();

    // Timeout：會喚醒
    let mut timeout = make_entry("timeout", Status::Stopped);
    timeout.stop_reason = Some(StopReason::Timeout);
    register(timeout);
    assert!(has_finished_main());

    BACKGROUND_TASKS.lock().unwrap_or_else(|e| e.into_inner()).clear();

    // User：不喚醒
    let mut user = make_entry("user", Status::Stopped);
    user.stop_reason = Some(StopReason::User);
    register(user);
    assert!(!has_finished_main());

    BACKGROUND_TASKS.lock().unwrap_or_else(|e| e.into_inner()).clear();

    // Leave：不喚醒
    let mut leave = make_entry("leave", Status::Stopped);
    leave.stop_reason = Some(StopReason::Leave);
    register(leave);
    assert!(!has_finished_main());

    BACKGROUND_TASKS.lock().unwrap_or_else(|e| e.into_inner()).clear();

    // Detached：不喚醒
    let mut detached = make_entry("detached", Status::Exited);
    detached.detached = true;
    register(detached);
    assert!(!has_finished_main());
}
