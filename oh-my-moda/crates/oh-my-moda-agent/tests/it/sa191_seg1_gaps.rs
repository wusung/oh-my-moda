//! SA-191 第 1 段缺補的測試（G1～G8，見 handoff/SA-191-seg2-lead.md）。
//!
//! 第 1 段的背景任務註冊表屬於整個行程，並行會互相停掉，因此每個測試第一行
//! 都寫 `crate::isolated::isolated!();`。不送任何真實訊號給系統行程（G7 原則）。

#![cfg(unix)]

use oh_my_moda_agent::tool::bash::tasks;
use oh_my_moda_agent::tool::{BashTool, Tool};
use libc;
use serde_json::json;
use std::fs;
use std::path::Path;
use std::time::{Duration, Instant};
use tokio::io::AsyncReadExt as _;

fn background_tool(tmp: &std::path::Path) -> BashTool {
    BashTool::new()
        .with_tasks_dir(tmp.to_path_buf())
        .with_unattended(true)
        .with_text_prompt(true)
}

/// 讀輸出檔的第一行（行程編號），最多等待 `wait`。
async fn first_line(output_file: &Path, wait: Duration) -> String {
    let start = Instant::now();
    let mut interval = tokio::time::interval(Duration::from_millis(100));
    interval.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
    while Instant::now() - start < wait {
        interval.tick().await;
        if let Ok(content) = fs::read_to_string(output_file) {
            if let Some(line) = content.lines().next() {
                return line.trim().to_string();
            }
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    String::new()
}

#[tokio::test]
async fn background_output_limit_stops_command() {
    crate::isolated::isolated!();
    // G3：輸出超過上限時停止命令，原因為輸出超限。上限用測試可傳入的小值，不真的寫 1 GiB。
    let tmp = tempfile::tempdir().unwrap();
    let tool = background_tool(tmp.path());

    let result = tool
        .invoke(json!({
            "command": "echo $$; yes",
            "run_in_background": true,
            "timeout": 60000,
            "output_limit_bytes": 1024,
        }))
        .await;
    assert!(result.is_ok(), "expected ok, got {result:?}");
    let value = result.unwrap();
    let task_id = value.get("task_id").and_then(|v| v.as_str()).expect("task_id 缺失");
    let _ = task_id;
    let output_file = value.get("output_file").and_then(|v| v.as_str()).expect("output_file 缺失");

    // 讀出 shell 行程編號，等它因輸出超限被停止（kill 0 查不到即為停止）。
    let pid_str = first_line(Path::new(output_file), Duration::from_secs(10)).await;
    let pid: i32 = pid_str.parse().expect("應能從輸出檔讀出行程編號");
    assert!(pid > 1, "行程編號應大於 1，實際: {pid}");

    let mut last_alive = false;
    let start = Instant::now();
    while Instant::now() - start < Duration::from_secs(10) {
        last_alive = unsafe { libc::kill(pid, 0) == 0 };
        if !last_alive {
            break;
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    assert!(!last_alive, "命令 {pid} 應因輸出超限而停止");

    // 輸出檔不應無限增長（不真的寫 1 GiB）。
    let size = fs::metadata(Path::new(output_file)).map(|m| m.len()).unwrap_or(0);
    assert!(
        size < 1_000_000,
        "輸出檔應被上限截斷，實際 {size} bytes"
    );
}

#[tokio::test]
async fn stop_all_with_no_tasks_returns_quickly() {
    crate::isolated::isolated!();
    // G6：沒有背景任務時，stop_all 應在 1 秒內返回（不掛起、不送訊號到無關行程）。
    let start = Instant::now();
    tasks::stop_all().await;
    let elapsed = start.elapsed();
    assert!(
        elapsed < Duration::from_secs(1),
        "stop_all 無任務時應在 1 秒內返回，實際 {elapsed:?}"
    );
}
