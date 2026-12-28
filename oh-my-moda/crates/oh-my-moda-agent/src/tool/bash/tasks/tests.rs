use super::*;

/// 測試專用鎖：每個測試開頭先取，避免並行測試互相清空全域註冊表。
static TEST_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn make_entry(task_id: &str, status: Status) -> Entry {
    Entry {
        task_id: task_id.to_string(),
        // 不存在的群組（超過 pid_max）。不可用 1：killpg(1) 會停掉使用者的所有行程（2026-12-28 事故）。
        pgid: i32::MAX as u32,
        group_alive: true,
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
    let _lock = TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    BACKGROUND_TASKS.lock().unwrap_or_else(|e| e.into_inner()).clear();
    for i in 0..MAX_ENTRIES {
        assert!(register(make_entry(&format!("run-{i}"), Status::Running)).is_ok());
    }
    assert!(register(make_entry("extra", Status::Running)).is_err());
}

#[test]
fn register_evicts_oldest_finished_when_full() {
    // T7：達上限時只淘汰最舊的一筆已結束項目。Running 不淘汰。
    let _lock = TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    BACKGROUND_TASKS.lock().unwrap_or_else(|e| e.into_inner()).clear();
    for i in 0..MAX_ENTRIES {
        if i < MAX_ENTRIES - 1 {
            assert!(register(make_entry(&format!("run-{i}"), Status::Running)).is_ok());
        } else {
            assert!(register(make_entry(&format!("run-{i}"), Status::Exited)).is_ok());
        }
    }
    // run-99 是唯一已結束項目，應被淘汰；run-0（Running）保留。
    assert!(register(make_entry("new", Status::Running)).is_ok());
    let tasks = BACKGROUND_TASKS.lock().unwrap_or_else(|e| e.into_inner());
    assert_eq!(tasks.len(), MAX_ENTRIES);
    assert!(!tasks.iter().any(|e| e.task_id == "run-99"));
    assert!(tasks.iter().any(|e| e.task_id == "run-0"));
    assert!(tasks.iter().any(|e| e.task_id == "new"));
    drop(tasks);
}

#[test]
fn mark_exited_and_stopped_only_from_running_once() {
    // 裁決 10：只有 Running 可轉換，且只寫一次。
    let _lock = TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    BACKGROUND_TASKS.lock().unwrap_or_else(|e| e.into_inner()).clear();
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
    let _lock = TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    BACKGROUND_TASKS.lock().unwrap_or_else(|e| e.into_inner()).clear();
    register(make_entry("t1", Status::Running));
    set_pgid("t1", 42);
    assert_eq!(super::entry("t1").unwrap().pgid, 42);
}

#[test]
fn remove_entry_releases_slot() {
    // lead 督導 7：spawn 失敗時釋放名額。
    let _lock = TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    BACKGROUND_TASKS.lock().unwrap_or_else(|e| e.into_inner()).clear();
    register(make_entry("t1", Status::Running));
    assert!(remove_entry("t1"));
    assert!(!super::entry("t1").is_some());
    assert!(!remove_entry("t1")); // 已不存在
}

#[tokio::test]
async fn stop_subagent_tasks_only_stops_subagent() {
    // T4：子代理結束時只停止其啟動的背景任務，主對話不受影響。
    let _lock = TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    BACKGROUND_TASKS.lock().unwrap_or_else(|e| e.into_inner()).clear();
    let subagent_id = Uuid::new_v4();
    register(make_entry("main-task", Status::Running)); // Starter::Main
    let mut sub = make_entry("sub-task", Status::Running);
    sub.starter = Starter::Subagent(subagent_id);
    register(sub);

    stop_subagent_tasks(subagent_id).await;

    // 主對話的任務不受影響，仍為 Running。
    assert!(matches!(
        super::entry("main-task").unwrap().status,
        Status::Running
    ));
    // 子代理的任務被標記 Stopped，原因為 SubagentEnd。
    let sub_entry = super::entry("sub-task").unwrap();
    assert!(matches!(sub_entry.status, Status::Stopped));
    assert_eq!(sub_entry.stop_reason, Some(StopReason::SubagentEnd));
}

#[tokio::test]
async fn stop_all_stops_main_tasks() {
    // T4 反向：stop_all 停止主對話的背景任務。
    let _lock = TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    BACKGROUND_TASKS.lock().unwrap_or_else(|e| e.into_inner()).clear();
    register(make_entry("main-task", Status::Running));

    stop_all().await;

    assert!(matches!(
        super::entry("main-task").unwrap().status,
        Status::Stopped
    ));
    assert_eq!(
        super::entry("main-task").unwrap().stop_reason,
        Some(StopReason::Leave)
    );
}

#[test]
fn stop_reason_output_limit_not_overwritten() {
    // T7 停止原因：輸出超限先記 stop_reason，mark_stopped 不覆寫。
    let _lock = TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    BACKGROUND_TASKS.lock().unwrap_or_else(|e| e.into_inner()).clear();
    register(make_entry("t1", Status::Running));

    mark_stopping("t1", StopReason::OutputLimit);
    assert_eq!(
        super::entry("t1").unwrap().stop_reason,
        Some(StopReason::OutputLimit)
    );

    // 再送一個 Timeout，不應覆寫已有的 OutputLimit。
    mark_stopped("t1", StopReason::Timeout);
    assert_eq!(
        super::entry("t1").unwrap().stop_reason,
        Some(StopReason::OutputLimit)
    );
}

#[test]
fn group_alive_cleared_after_group_exits() {
    // T2：shell 已結束後 group_alive 為 false，避免 stop_all 誤殺重用 pgid 的無關行程。
    let _lock = TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    BACKGROUND_TASKS.lock().unwrap_or_else(|e| e.into_inner()).clear();
    register(make_entry("t1", Status::Running));
    set_group_alive("t1", false);

    let entry = super::entry("t1").unwrap();
    assert!(!entry.group_alive);
    // pgid 設為不存在的號碼，is_running 應為 false。
    assert!(!proc_group::is_running(entry.pgid));
}

#[cfg(unix)]
#[test]
fn group_one_and_zero_are_never_signalled() {
    // 訊號 0 只查詢：沒有防護時群組 1 會回報「存在」。
    assert!(!proc_group::is_running(1));
    assert!(!proc_group::is_running(0));
}

#[cfg(unix)]
#[tokio::test]
async fn stop_of_exited_entry_sends_no_signal() {
    use std::os::unix::process::CommandExt as _;
    let _lock = TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    BACKGROUND_TASKS.lock().unwrap_or_else(|e| e.into_inner()).clear();
    // 測試自己啟動的另一個行程群組（不使用 0、1）；測試結束前自行清掉。
    let mut own = std::process::Command::new("sleep").arg("30").process_group(0).spawn().unwrap();
    let mut item = make_entry("exited-task", Status::Exited);
    item.pgid = own.id();
    item.exit_code = Some(7);
    register(item).unwrap();

    assert!(stop("exited-task", StopReason::User).await.is_ok());

    assert!(own.try_wait().unwrap().is_none(), "已結束的項目不得送訊號");
    let stored = entry("exited-task").unwrap();
    assert_eq!(stored.status, Status::Exited);
    assert_eq!(stored.exit_code, Some(7));
    assert_eq!(stored.stop_reason, None);
    let _ = own.kill();
    let _ = own.wait();
    BACKGROUND_TASKS.lock().unwrap_or_else(|e| e.into_inner()).clear();
}
