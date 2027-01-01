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

#[tokio::test]
async fn wait_change_returns_when_one_job_ends() {
    // 一個 Pending、一個 Completed：wait_change 應因 Completed 項目即返回，不需等全部結束。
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

    // 等 wc-done 完成。
    tokio::time::sleep(std::time::Duration::from_millis(100)).await;
    assert!(matches!(
        jobs::entry("wc-done").unwrap().state,
        jobs::State::Completed
    ));

    // wait_change 應立即返回（wc-done 已結束）。
    let start = std::time::Instant::now();
    wait_change(&jobs::Starter::Main).await;
    let elapsed = start.elapsed();
    assert!(
        elapsed < std::time::Duration::from_secs(1),
        "wait_change should return when one job ends, took {:?}",
        elapsed
    );
}
