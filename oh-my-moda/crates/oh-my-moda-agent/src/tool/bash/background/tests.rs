use super::*;
use crate::tool::bash::BashTool;
use crate::tool::Tool;
use serde_json::json;

/// 前景命令不列出；背景命令列出到結束為止，且只算在啟動時的目錄。
#[tokio::test]
async fn background_commands_are_listed_until_they_end() {
    let _lock = crate::tool::bash::tasks::TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let dir = tempfile::tempdir().unwrap();
    let stop = dir.path().join("stop");
    let cwd = std::env::current_dir().unwrap();
    let mine = || running_in(&cwd).into_iter().filter(|t| t.command.contains(stop.to_str().unwrap())).collect::<Vec<_>>();
    let run = |command: String| async move { BashTool::new().invoke(json!({"command": command})).await.unwrap() };

    run(format!("test -e '{}'", stop.display())).await;
    assert!(mine().is_empty());
    // 最多約 60 秒，測試失敗也會自行結束。
    run(format!("\n for i in $(seq 1200); do test -e '{}' && break; sleep 0.05; done >/dev/null 2>&1 &", stop.display())).await;
    let tasks = mine();
    assert_eq!(tasks.len(), 1);
    assert!(tasks[0].shown().starts_with("for i in") && tasks[0].shown().chars().count() <= MAX_SHOWN);
    assert!(!running_in(dir.path()).contains(&tasks[0]));

    std::fs::write(&stop, "").unwrap();
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(30);
    // SAFETY: 訊號 0 只查詢群組是否存在。沒有回收行程的 init 時（容器）殭屍會留著，不判定失敗。
    while !mine().is_empty() && std::time::Instant::now() < deadline {
        tokio::time::sleep(std::time::Duration::from_millis(20)).await;
    }
    let zombie = || std::fs::read_to_string(format!("/proc/{}/stat", tasks[0].group)).is_ok_and(|s| s.contains(") Z "));
    assert!(mine().is_empty() || zombie());
}
