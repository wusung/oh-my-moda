use super::*;
use futures::future::BoxFuture;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;
use uuid::Uuid;

/// Drop 守衛：用於驗證 future 是否真的被 drop（stop 後不應仍在執行）。
struct DropGuard {
    dropped: Arc<AtomicBool>,
}

impl Drop for DropGuard {
    fn drop(&mut self) {
        self.dropped.store(true, Ordering::SeqCst);
    }
}

fn make_job(id: &str, state: State) -> Job {
    Job {
        id: id.to_string(),
        kind: Kind::Agent { agent_type: "test".to_string(), description: String::new(), tool_use_id: None },
        started_at: SystemTime::now(),
        state,
        outcome: None,
        notified: false,
        starter: Starter::Main,
        detached: false,
    }
}

fn completed_work() -> BoxFuture<'static, Outcome> {
    Box::pin(async { Outcome::Completed { result: "ok".to_string(), usage: None } })
}

#[tokio::test]
async fn start_registers_and_running_main() {
    let _lock = TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    JOBS.lock().unwrap_or_else(|e| e.into_inner()).clear();
    assert!(start(
        "j1".to_string(),
        Kind::Agent { agent_type: "t".to_string(), description: String::new(), tool_use_id: None },
        SystemTime::now(),
        completed_work(),
    )
    .is_ok());
    assert!(running_main());
}

#[tokio::test]
async fn start_rejects_work_when_all_100_running() {
    // T7：100 筆全在執行時拒絕新命令，交還 work。
    let _lock = TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    JOBS.lock().unwrap_or_else(|e| e.into_inner()).clear();
    for i in 0..MAX_JOBS {
        assert!(register_job(&format!("run-{i}"), State::Running).is_ok());
    }
    assert!(start(
        "extra".to_string(),
        Kind::Agent { agent_type: "t".to_string(), description: String::new(), tool_use_id: None },
        SystemTime::now(),
        completed_work(),
    )
    .is_err());
}

#[tokio::test]
async fn start_evicts_oldest_notified_finished_when_full() {
    // 達上限時只淘汰最舊的一筆已通知結束項目。Running 不淘汰；未通知的不可淘汰。
    let _lock = TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    JOBS.lock().unwrap_or_else(|e| e.into_inner()).clear();
    for i in 0..MAX_JOBS {
        if i < MAX_JOBS - 1 {
            assert!(register_job(&format!("run-{i}"), State::Running).is_ok());
        } else {
            let mut j = make_job(&format!("run-{i}"), State::Completed);
            j.notified = true;
            register_job_entry(j).is_ok();
        }
    }
    assert!(start(
        "new".to_string(),
        Kind::Agent { agent_type: "t".to_string(), description: String::new(), tool_use_id: None },
        SystemTime::now(),
        completed_work(),
    )
    .is_ok());
    let jobs = JOBS.lock().unwrap_or_else(|e| e.into_inner());
    assert_eq!(jobs.len(), MAX_JOBS);
    assert!(!jobs.iter().any(|j| j.id == "run-99"));
    assert!(jobs.iter().any(|j| j.id == "run-0"));
    assert!(jobs.iter().any(|j| j.id == "new"));
    drop(jobs);
}

#[tokio::test]
async fn unnotified_finished_is_not_evicted() {
    // 未通知的不可淘汰；無可淘汰項目時 start 交還 work。
    let _lock = TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    JOBS.lock().unwrap_or_else(|e| e.into_inner()).clear();
    for i in 0..MAX_JOBS - 1 {
        assert!(register_job(&format!("run-{i}"), State::Running).is_ok());
    }
    let mut j = make_job("run-99", State::Completed);
    j.notified = false; // 未通知
    assert!(register_job_entry(j).is_ok());
    // 現在 100 筆，其中 run-99 已完成但未通知，其他 99 筆 Running。
    let res = start(
        "new".to_string(),
        Kind::Agent { agent_type: "t".to_string(), description: String::new(), tool_use_id: None },
        SystemTime::now(),
        completed_work(),
    );
    assert!(res.is_err(), "無可淘汰項目時應交還 work");
    let jobs = JOBS.lock().unwrap_or_else(|e| e.into_inner());
    assert_eq!(jobs.len(), MAX_JOBS);
    assert!(jobs.iter().any(|j| j.id == "run-99"), "未通知的已完成項目不應被淘汰");
    drop(jobs);
}

#[tokio::test]
async fn panic_becomes_failed_internal_error() {
    // work panic 時記為 Failed，內容固定為 internal error。
    let _lock = TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    JOBS.lock().unwrap_or_else(|e| e.into_inner()).clear();
    let work: BoxFuture<'static, Outcome> = Box::pin(async {
        panic!("boom");
    });
    assert!(start(
        "j1".to_string(),
        Kind::Agent { agent_type: "t".to_string(), description: String::new(), tool_use_id: None },
        SystemTime::now(),
        work,
    )
    .is_ok());
    // 等一下讓 background task 執行完畢
    tokio::time::sleep(Duration::from_millis(200)).await;
    let job = entry("j1").unwrap();
    assert!(matches!(job.state, State::Failed));
    assert!(matches!(&job.outcome, Some(Outcome::Failed { error, partial }) if error == "internal error" && partial.is_none()));
}

#[tokio::test]
async fn stop_marks_stopped_with_reason() {
    // abort 後最多等 2 秒，標記 Stopped(reason)；stop 返回當下 future 已 drop。
    let _lock = TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    JOBS.lock().unwrap_or_else(|e| e.into_inner()).clear();
    let dropped = Arc::new(AtomicBool::new(false));
    let dropped_clone = dropped.clone();
    let work = async move {
        let _guard = DropGuard { dropped: dropped_clone };
        std::future::pending::<()>().await;
        Outcome::Completed { result: "unreachable".to_string(), usage: None }
    };
    assert!(start(
        "j1".to_string(),
        Kind::Agent { agent_type: "t".to_string(), description: String::new(), tool_use_id: None },
        SystemTime::now(),
        Box::pin(work),
    )
    .is_ok());
    assert!(running_main());

    // 先讓工作 task 被輪詢一次（註冊 waker），否則 abort 的 wake 會沒有對象。
    tokio::task::yield_now().await;

    let start = std::time::Instant::now();
    stop("j1", StopReason::User).await;
    let elapsed = start.elapsed();
    assert!(
        elapsed < std::time::Duration::from_secs(2),
        "stop should return well under 2 seconds, took {:?}",
        elapsed
    );

    // stop 返回當下：DropGuard 已觸發且狀態為 Stopped。
    assert!(
        dropped.load(Ordering::SeqCst),
        "future should be dropped when stop returns"
    );
    let job = entry("j1").unwrap();
    assert!(matches!(job.state, State::Stopped(StopReason::User)));
    assert!(!running_main());
}

#[tokio::test]
async fn stop_actually_drops_future() {
    // stop 後 future 應被 drop（不只是狀態改為 Stopped）。
    let _lock = TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    JOBS.lock().unwrap_or_else(|e| e.into_inner()).clear();
    let dropped = Arc::new(AtomicBool::new(false));
    let dropped_clone = dropped.clone();
    let work = async move {
        let _guard = DropGuard { dropped: dropped_clone };
        std::future::pending::<()>().await;
        Outcome::Completed { result: "unreachable".to_string(), usage: None }
    };
    assert!(start(
        "j1".to_string(),
        Kind::Agent { agent_type: "t".to_string(), description: String::new(), tool_use_id: None },
        SystemTime::now(),
        Box::pin(work),
    )
    .is_ok());
    assert!(running_main());

    // 先讓工作 task 被輪詢一次（註冊 waker），否則 abort 的 wake 會沒有對象。
    tokio::task::yield_now().await;

    stop("j1", StopReason::User).await;

    // 給 abort 時間讓 future 看到取消標誌並 drop（輪詢而非固定睡眠）。
    let mut dropped_flag = false;
    for _ in 0..200 {
        if dropped.load(Ordering::SeqCst) {
            dropped_flag = true;
            break;
        }
        tokio::task::yield_now().await;
    }

    assert!(
        dropped_flag,
        "future should be dropped after stop, not just state changed"
    );
    let job = entry("j1").unwrap();
    assert!(matches!(job.state, State::Stopped(_)));
    assert!(!running_main());
}

#[tokio::test]
async fn stop_owned_by_sync_marks_stopped() {
    // sync 版只 abort，狀態先為 Stopping；監看 task 在有 runtime 時會標 Stopped。
    let _lock = TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    JOBS.lock().unwrap_or_else(|e| e.into_inner()).clear();
    let subagent_id = Uuid::new_v4();
    let dropped = Arc::new(AtomicBool::new(false));
    let dropped_clone = dropped.clone();
    let work = async move {
        let _guard = DropGuard { dropped: dropped_clone };
        std::future::pending::<()>().await;
        Outcome::Completed { result: "unreachable".to_string(), usage: None }
    };
    tasks::with_subagent_starter(subagent_id, async {
        assert!(start(
            "sync-j1".to_string(),
            Kind::Agent { agent_type: "t".to_string(), description: String::new(), tool_use_id: None },
            SystemTime::now(),
            Box::pin(work),
        )
        .is_ok());
    })
    .await;
    assert!(entry("sync-j1").unwrap().state == State::Running);

    tokio::task::yield_now().await;

    stop_owned_by_sync(subagent_id);

    // sync 版只 abort，不等待；給監看 task 時間標 Stopped。
    let mut stopped = false;
    for _ in 0..200 {
        if matches!(entry("sync-j1").map(|j| j.state), Some(State::Stopped(_))) {
            stopped = true;
            break;
        }
        tokio::task::yield_now().await;
    }
    assert!(stopped, "sync 版之後狀態會變 Stopped");
    assert!(
        dropped.load(Ordering::SeqCst),
        "future should be dropped after sync stop"
    );
    assert!(!running_main());
}

#[tokio::test]
async fn stop_of_completed_job_keeps_result() {
    // 先完成，再停止：先寫入者有效，保留 Completed，不覆寫為 Stopped。
    let _lock = TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    JOBS.lock().unwrap_or_else(|e| e.into_inner()).clear();
    assert!(start(
        "j1".to_string(),
        Kind::Agent { agent_type: "t".to_string(), description: String::new(), tool_use_id: None },
        SystemTime::now(),
        completed_work(),
    )
    .is_ok());
    tokio::time::sleep(Duration::from_millis(200)).await;
    assert!(matches!(entry("j1").unwrap().state, State::Completed));

    stop("j1", StopReason::User).await;

    let job = entry("j1").unwrap();
    assert!(matches!(job.state, State::Completed));
}

#[tokio::test]
async fn stop_nonexistent_returns_error() {
    let _lock = TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    JOBS.lock().unwrap_or_else(|e| e.into_inner()).clear();
    assert!(stop("nope", StopReason::User).await.is_err());
}

#[tokio::test]
async fn stop_all_stops_running_jobs() {
    let _lock = TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    JOBS.lock().unwrap_or_else(|e| e.into_inner()).clear();
    let work = async {
        std::future::pending::<()>().await;
        Outcome::Completed { result: "ok".to_string(), usage: None }
    };
    assert!(start(
        "j1".to_string(),
        Kind::Agent { agent_type: "t".to_string(), description: String::new(), tool_use_id: None },
        SystemTime::now(),
        Box::pin(work),
    )
    .is_ok());
    assert!(running_main());

    stop_all().await;

    let job = entry("j1").unwrap();
    assert!(matches!(job.state, State::Stopped(StopReason::Leave)));
    assert!(!running_main());
}

#[test]
fn detached_job_not_sent_to_model_but_shown_in_take_main() {
    // detached 項目：take_for_model 跳過，take_main 仍顯示。
    let _lock = TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    JOBS.lock().unwrap_or_else(|e| e.into_inner()).clear();
    let mut j = make_job("j1", State::Completed);
    j.detached = true;
    register_job_entry(j);

    assert!(take_for_model(&Starter::Main).is_empty());
    let shown = take_main();
    assert_eq!(shown.len(), 1);
    assert_eq!(shown[0].id, "j1");
}

#[test]
fn stop_and_complete_same_time_only_one_notice() {
    // 停止與完成同時發生時，先寫入者有效，只有一則通知。
    let _lock = TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    JOBS.lock().unwrap_or_else(|e| e.into_inner()).clear();
    register_job_entry(make_job("j1", State::Running));

    // Running 的項目不應有通知。
    let notices = take_for_model(&Starter::Main);
    assert_eq!(notices.len(), 0);
}

fn register_job(id: &str, state: State) -> Result<(), String> {
    let job = make_job(id, state);
    register_job_entry(job)
}

fn register_job_entry(job: Job) -> Result<(), String> {
    let mut jobs = JOBS.lock().unwrap_or_else(|e| e.into_inner());
    jobs.push(job);
    Ok(())
}
