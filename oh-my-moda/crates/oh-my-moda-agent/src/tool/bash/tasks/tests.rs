use super::*;

fn make_entry(task_id: &str, status: Status) -> Entry {
    Entry {
        task_id: task_id.to_string(),
        pgid: 1,
        command: format!("cmd {task_id}"),
        description: None,
        started_at: SystemTime::now(),
        status,
        exit_code: None,
        stop_reason: None,
        output_file: std::env::temp_dir().join(format!("{task_id}.out")),
        cwd: std::env::temp_dir(),
        starter: Starter::Main,
        notified: false,
    }
}

#[test]
fn register_rejects_when_all_100_running() {
    // T7：100 筆全在執行時拒絕新命令。
    BACKGROUND_TASKS.lock().unwrap().clear();
    for i in 0..MAX_ENTRIES {
        assert!(register(make_entry(&format!("run-{i}"), Status::Running)).is_ok());
    }
    assert!(register(make_entry("extra", Status::Running)).is_err());
}

#[test]
fn register_evicts_oldest_finished_when_full() {
    // T7：達上限時只淘汰最舊的一筆已結束項目。
    BACKGROUND_TASKS.lock().unwrap().clear();
    for i in 0..MAX_ENTRIES {
        if i < MAX_ENTRIES - 1 {
            assert!(register(make_entry(&format!("run-{i}"), Status::Running)).is_ok());
        } else {
            assert!(register(make_entry(&format!("run-{i}"), Status::Exited)).is_ok());
        }
    }
    // 最舊的一筆已結束項目被淘汰，新項目註冊成功。
    assert!(register(make_entry("new", Status::Running)).is_ok());
    let tasks = BACKGROUND_TASKS.lock().unwrap();
    assert_eq!(tasks.len(), MAX_ENTRIES);
    assert!(!tasks.iter().any(|e| e.task_id == "run-0"));
    assert!(tasks.iter().any(|e| e.task_id == "new"));
    drop(tasks);
}

#[test]
fn mark_exited_and_stopped_only_from_running_once() {
    // 裁決 10：只有 Running 可轉換，且只寫一次。
    BACKGROUND_TASKS.lock().unwrap().clear();
    register(make_entry("t1", Status::Running));
    mark_exited("t1", Some(0));
    assert!(matches!(super::entry("t1").unwrap().status, Status::Exited));
    mark_exited("t1", Some(1)); // 已非 Running，應忽略
    assert!(matches!(super::entry("t1").unwrap().status, Status::Exited));
    assert_eq!(super::entry("t1").unwrap().exit_code, Some(0));
}

#[test]
fn set_pgid_updates_entry() {
    // lead 督導 7：spawn 後補填 pgid。
    BACKGROUND_TASKS.lock().unwrap().clear();
    register(make_entry("t1", Status::Running));
    set_pgid("t1", 42);
    assert_eq!(super::entry("t1").unwrap().pgid, 42);
}

#[test]
fn remove_entry_releases_slot() {
    // lead 督導 7：spawn 失敗時釋放名額。
    BACKGROUND_TASKS.lock().unwrap().clear();
    register(make_entry("t1", Status::Running));
    assert!(remove_entry("t1"));
    assert!(!super::entry("t1").is_some());
    assert!(!remove_entry("t1")); // 已不存在
}
