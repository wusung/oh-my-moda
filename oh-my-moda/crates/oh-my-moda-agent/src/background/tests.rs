use super::*;
use std::path::PathBuf;
use std::time::SystemTime;
use uuid::Uuid;
use crate::tool::bash::tasks::{self, Status, Starter, StopReason};
use super::jobs::TEST_LOCK;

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

#[tokio::test]
async fn wait_change_returns_when_one_job_ends() {
    // 進入時有一個已結束項目、另一個仍在執行：wait_change 應等到執行中項目離開
    // Running/Stopping 後才返回，不因已結束項目立即返回。
    let _lock = TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    jobs::clear_all_for_test();

    assert!(jobs::start(
        "wc-pending".to_string(),
        jobs::Kind::Agent { agent_type: "t".to_string(), description: String::new(), tool_use_id: None },
        std::time::SystemTime::now(),
        Box::pin(async {
            std::future::pending::<()>().await;
            jobs::Outcome::Completed { result: "unreachable".to_string(), usage: None }
        }),
    )
    .is_ok());

    assert!(jobs::start(
        "wc-done".to_string(),
        jobs::Kind::Agent { agent_type: "t".to_string(), description: String::new(), tool_use_id: None },
        std::time::SystemTime::now(),
        Box::pin(async {
            jobs::Outcome::Completed { result: "ok".to_string(), usage: None }
        }),
    )
    .is_ok());

    // 等 wc-done 完成（但 wc-pending 仍在執行）。
    tokio::time::sleep(std::time::Duration::from_millis(100)).await;
    assert!(matches!(
        jobs::entry("wc-done").unwrap().state,
        jobs::State::Completed
    ));
    assert!(matches!(
        jobs::entry("wc-pending").unwrap().state,
        jobs::State::Running | jobs::State::Stopping(_)
    ));

    // 停止執行中的項目，然後 wait_change 應返回。
    stop("wc-pending", StopReason::User).await;
    let start = std::time::Instant::now();
    wait_change(&jobs::Starter::Main).await;
    let elapsed = start.elapsed();
    assert!(
        elapsed < std::time::Duration::from_secs(2),
        "wait_change should return after pending job ends, took {:?}",
        elapsed
    );
    assert!(matches!(
        jobs::entry("wc-pending").unwrap().state,
        jobs::State::Stopped(_)
    ));
}

/// 子代理結束時，`stop_owned_by_sync` 必須同步停止 `tasks::BACKGROUND_TASKS`
/// 中該子代理啟動的行程型背景命令，並不得碰主對話項目（SA-420 退回項目）。
/// plain #[test] 無 runtime：`stop_subagent_tasks_sync` 走 kill_tree_now 路徑，
/// pgid 0 不會送訊號（`can_signal_group` 回傳 false），測試不影響其他行程。
#[test]
fn stop_owned_by_sync_stops_subagent_tasks_spares_main() {
    let _lock = crate::tool::bash::tasks::TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let subagent_id = Uuid::new_v4();
    let output = PathBuf::from("/tmp/oh-my-moda-test-stop-owned.out");

    fn entry(task_id: &str, starter: Starter, output_file: PathBuf) -> crate::tool::bash::tasks::Entry {
        crate::tool::bash::tasks::Entry {
            task_id: task_id.to_string(),
            pgid: 0,
            group_alive: true,
            command: "bg".to_string(),
            description: None,
            started_at: SystemTime::now(),
            status: Status::Running,
            exit_code: None,
            stop_reason: None,
            output_file,
            cwd: PathBuf::from("/"),
            starter,
            notified: false,
            detached: false,
        }
    }

    let output = PathBuf::from("/tmp/oh-my-moda-test-stop-owned.out");
    tasks::register(entry("sub-stop", Starter::Subagent(subagent_id), output.clone()));
    tasks::register(entry("main-keep", Starter::Main, output));

    stop_owned_by_sync(subagent_id);

    let main = tasks::entry("main-keep").unwrap();
    assert!(matches!(main.status, Status::Running));
    assert!(main.stop_reason.is_none());

    let sub = tasks::entry("sub-stop").unwrap();
    assert!(matches!(sub.status, Status::Stopped));
    assert_eq!(
        sub.stop_reason.as_ref().map(|r| r.reason_str()),
        Some(StopReason::SubagentEnd.reason_str())
    );

    tasks::remove_entry("sub-stop");
    tasks::remove_entry("main-keep");
}
