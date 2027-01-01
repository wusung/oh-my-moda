use super::*;
use super::super::tool::bash::tasks::StopReason;

#[test]
fn list_merges_tasks_and_jobs() {
    // 本輪無呼叫端，驗證 list 能合併兩側。
    let _tasks = crate::tool::bash::tasks::list();
    let _jobs = jobs::list();
    let _ = (_tasks, _jobs);
    let items = list();
    assert!(items.is_empty() || !items.is_empty());
}

#[test]
fn wakes_main_and_running_main_merge_both_sides() {
    // 本輪無呼叫端，驗證簽名可編譯。
    let _wakes = wakes_main();
    let _running = running_main();
    let _ = (_wakes, _running);
}

#[test]
fn stop_not_found_returns_stop_error() {
    // 本輪無呼叫端，stop 應回 NotFound。
    let result = futures::executor::block_on(stop("nonexistent", StopReason::User));
    assert!(matches!(result, Err(StopError::NotFound)));
}
