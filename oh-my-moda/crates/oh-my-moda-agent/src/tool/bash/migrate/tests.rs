use super::*;
#[cfg(unix)]
use crate::tool::bash::capture::Limits;
#[cfg(unix)]
use crate::tool::bash::proc_group::{is_running, run_foreground, Foreground};
#[cfg(unix)]
use crate::tool::bash::tasks::StopReason;
#[cfg(unix)]
use std::time::Duration;

#[cfg(unix)]
async fn wait_until(mut cond: impl FnMut() -> bool, wait: std::time::Duration) -> bool {
    let start = std::time::Instant::now();
    while start.elapsed() < wait {
        if cond() {
            return true;
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    cond()
}

/// 移入後到期（裁決 4）：狀態為已停止、停止原因為時限到期、行程群組不存在。
#[cfg(unix)]
#[tokio::test]
async fn moved_command_expires_with_timeout_reason_and_group_is_gone() {
    let _lock = crate::tool::bash::tasks::TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let tmp = tempfile::tempdir().unwrap();
    let mut cmd = tokio::process::Command::new("sh");
    cmd.args(["-c", "sleep 100 & wait"]);
    let pending = match run_foreground(cmd, Duration::from_millis(100), Limits::default(), tasks::make_task_id(), u64::MAX)
        .await
        .unwrap()
    {
        Foreground::Pending(pending) => pending,
        Foreground::Done(_) => panic!("應逾時"),
    };
    let pgid = pending.pgid();
    let value = migrate(
        pending,
        None,
        Migrate {
            command: "sleep 100 & wait",
            description: None,
            tasks_dir: Some(tmp.path().to_path_buf()),
            limit: BackgroundTimeLimit { limit_ms: Some(300), explicit: false },
            output_limit: u64::MAX,
            timeout: Duration::from_secs(1),
            cwd: std::env::temp_dir(),
            starter: Starter::Main,
        },
    )
    .await
    .expect("應移入背景");
    let task_id = value["task_id"].as_str().unwrap().to_string();

    let stopped = wait_until(
        || tasks::entry(&task_id).is_some_and(|e| e.status == Status::Stopped),
        Duration::from_secs(10),
    )
    .await;
    assert!(stopped, "到期後應為已停止");
    let entry = tasks::entry(&task_id).unwrap();
    assert_eq!(entry.stop_reason, Some(StopReason::Timeout));
    assert!(wait_until(|| !is_running(pgid), Duration::from_secs(10)).await, "到期後行程群組仍在");
}

#[test]
fn sleep_as_first_word_is_blocked() {
    assert!(first_word_is_sleep("sleep 5"));
    assert!(first_word_is_sleep("A=1 sleep 5"));
    assert!(!first_word_is_sleep("sleeper"));
    assert!(!first_word_is_sleep("echo sleep"));
}

#[test]
fn cwd_changing_builtins_are_detected() {
    assert!(changes_cwd("cd /tmp && x"));
    assert!(changes_cwd("(cd a; b)"));
    assert!(changes_cwd("pushd x"));
    assert!(!changes_cwd("echo abcd"));
}
