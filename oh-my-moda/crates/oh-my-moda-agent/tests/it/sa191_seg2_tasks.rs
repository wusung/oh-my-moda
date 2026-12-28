//! SA-191 第 2 段 U6（AC-191-02）：`/tasks` 列出背景命令、可停止一筆（原因 `User`）、控制字元已清除。
//!
//! 測試行程的 stdin 為 null，`/tasks` 走非 TTY 路徑（只印清單），不會開選單。
//! Esc 取消選單需要 TTY，不在本測試覆蓋（見 Reply）。空清單的說明由單元測試覆蓋。
//! 會用到背景任務註冊表，第一行寫 `isolated!()`。

#![cfg(unix)]

use oh_my_moda_agent::slash_commands::tasks::{list_text, run, stop_by_user};
use oh_my_moda_agent::tool::bash::tasks;
use oh_my_moda_agent::tool::{BashTool, Tool};
use serde_json::json;

#[tokio::test]
async fn u6_tasks_lists_sanitized_and_stops_with_user_reason() {
    crate::isolated::isolated!();
    let tmp = tempfile::tempdir().unwrap();
    let tool = BashTool::new().with_tasks_dir(tmp.path().to_path_buf());
    let value = tool
        .invoke(json!({
            "command": "sleep 60 #\u{1b}[2J",
            "run_in_background": true,
            "timeout": 120000,
            "description": "long\u{1b}[31m job",
        }))
        .await
        .expect("背景登記應成功");
    let task_id = value["task_id"].as_str().unwrap().to_string();

    // 清單：執行中、描述已清除控制字元（裁決 8）。
    let text = list_text();
    assert!(text.contains("[執行中]"), "{text}");
    assert!(text.contains("long[31m job"), "{text}");
    assert!(!text.contains('\u{1b}'), "清單含 ESC：{text:?}");

    // 非 TTY：`/tasks` 只印清單（裁決 7）。
    let via_run = run().await;
    assert!(via_run.contains("[執行中]"), "{via_run}");

    // 停止一筆：原因為使用者停止。
    stop_by_user(&task_id).await.expect("停止應成功");
    assert_eq!(tasks::stop_reason_text(&task_id), Some("使用者要求停止背景任務"));
    let after = list_text();
    assert!(after.contains("[已停止]"), "{after}");
}
