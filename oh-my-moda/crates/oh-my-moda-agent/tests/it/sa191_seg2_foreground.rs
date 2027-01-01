//! SA-191 第 2 段：前景逾時移入背景（U1～U5、U9）。
//!
//! 每個測試第一行 `isolated!()`：會改環境變數，且背景任務註冊表屬於整個行程。
//! 「已停止」以標記檔不存在、或 `/proc/<pid>` 不存在為證，不只檢查輸出文字。

#![cfg(unix)]

use oh_my_moda_agent::tool::bash::tasks;
use oh_my_moda_agent::tool::{BashTool, Tool};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

const MOVED: &str = "Command did not complete within its 1000ms timeout and was moved to the background";

/// 設定前景時限（秒）；`isolated!()` 之後呼叫。
fn set_timeout_secs(secs: &str) {
    // SAFETY: 測試以 `isolated!()` 隔離；環境變數只由本測試在執行緒啟動前後設定。
    unsafe { std::env::set_var("OMMD_BASH_TIMEOUT_SECS", secs) };
}

fn interactive(tmp: &Path) -> BashTool {
    BashTool::new().with_tasks_dir(tmp.to_path_buf())
}

/// 輪詢直到條件成立或逾時。
async fn wait_until(mut cond: impl FnMut() -> bool, wait: Duration) -> bool {
    let start = Instant::now();
    while start.elapsed() < wait {
        if cond() {
            return true;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    cond()
}

/// 從移入結果取出 task_id 與輸出檔路徑。
fn moved_fields(value: &Value) -> (String, PathBuf) {
    let task_id = value["task_id"].as_str().expect("task_id 缺失").to_string();
    let output = PathBuf::from(value["output_file"].as_str().expect("output_file 缺失"));
    (task_id, output)
}

/// U1（AC-191-06）：逾時移入後命令繼續執行；輸出檔行號連續、不重複、不改順序。
#[tokio::test]
async fn u1_timeout_moves_to_background_and_output_stays_ordered() {
    crate::isolated::isolated!();
    set_timeout_secs("1");
    let tmp = tempfile::tempdir().unwrap();
    let tool = interactive(tmp.path());
    let value = tool
        .invoke(json!({"command": "for i in 1 2 3 4 5 6; do echo line$i; sleep 0.5; done; echo end"}))
        .await
        .expect("應移入背景而非失敗");
    assert_eq!(value["message"].as_str().unwrap().lines().next().unwrap(), MOVED);
    let (task_id, output) = moved_fields(&value);
    assert!(!task_id.is_empty());
    assert!(wait_until(|| std::fs::read_to_string(&output).is_ok_and(|s| s.contains("end")), Duration::from_secs(15)).await);
    let text = std::fs::read_to_string(&output).unwrap();
    let expected: String = (1..=6).map(|i| format!("line{i}\n")).collect::<String>() + "end\n";
    assert_eq!(text, expected);
    tasks::stop_all().await;
}

/// U2（AC-191-06、07）：裁決 2 的停止情況直接停止；群組不存在（標記檔不出現）；錯誤文字與原本相同。
#[tokio::test]
async fn u2_blocked_cases_stop_and_keep_timeout_error() {
    crate::isolated::isolated!();
    set_timeout_secs("1");
    let tmp = tempfile::tempdir().unwrap();
    let marker = tmp.path().join("marker");
    let command = format!("echo a; sleep 2; touch {}", marker.display());
    let sleep_first = format!("sleep 2 && touch {}", marker.display());

    // 命令第一個詞是 sleep。
    let err = interactive(tmp.path()).invoke(json!({"command": sleep_first})).await.unwrap_err();
    assert!(err.to_string().starts_with("Command timed out after 1000ms"), "{err}");

    // 裸模式。
    let err = interactive(tmp.path()).with_bare().invoke(json!({"command": command})).await.unwrap_err();
    assert!(err.to_string().starts_with("Command timed out after 1000ms"), "{err}");

    // CLAUDE_CODE_DISABLE_BACKGROUND_TASKS=1。
    // SAFETY: 見 set_timeout_secs。
    unsafe { std::env::set_var("CLAUDE_CODE_DISABLE_BACKGROUND_TASKS", "1") };
    let err = interactive(tmp.path()).invoke(json!({"command": command})).await.unwrap_err();
    assert!(err.to_string().starts_with("Command timed out after 1000ms"), "{err}");
    unsafe { std::env::remove_var("CLAUDE_CODE_DISABLE_BACKGROUND_TASKS") };

    // 註冊表 100 筆全在執行：先登記 100 筆背景 sleep。
    let filler = interactive(tmp.path());
    for _ in 0..100 {
        filler
            .invoke(json!({"command": "sleep 60", "run_in_background": true, "timeout": 120000}))
            .await
            .expect("背景登記應成功");
    }
    let err = interactive(tmp.path()).invoke(json!({"command": command})).await.unwrap_err();
    assert!(err.to_string().starts_with("Command timed out after 1000ms"), "{err}");

    // 停止後標記檔都不出現（群組已不存在）。
    tokio::time::sleep(Duration::from_secs(3)).await;
    assert!(!marker.exists(), "被停止的命令仍執行到最後");
    tasks::stop_all().await;
}

/// U3（AC-191-08）：移入的命令含 `cd` 時附上 cwd 說明，之後的前景命令仍在原目錄。
#[tokio::test]
async fn u3_cd_in_moved_command_adds_cwd_note_and_cwd_is_kept() {
    crate::isolated::isolated!();
    set_timeout_secs("1");
    let tmp = tempfile::tempdir().unwrap();
    let tool = interactive(tmp.path());
    let before = std::env::current_dir().unwrap();
    let value = tool
        .invoke(json!({"command": "echo a; cd /tmp; sleep 2; echo b"}))
        .await
        .expect("應移入背景");
    let message = value["message"].as_str().unwrap();
    assert!(message.contains("Session cwd remains"), "{message}");
    assert!(message.contains("do not apply to subsequent commands."), "{message}");
    let pwd = tool.invoke(json!({"command": "pwd"})).await.unwrap();
    assert_eq!(pwd["stdout"].as_str().unwrap().trim(), before.to_string_lossy());
    tasks::stop_all().await;
}

/// U4（第 1 段語意）：離開 ommd（`stop_all`）後，移入的命令與其孫行程都不殘留。
/// 注意：到期（10 分鐘／30 分鐘）路徑本測試不覆蓋；時限不可由環境變數調低，無法在測試內觸發。
#[tokio::test]
async fn u4_leaving_stops_moved_command_and_grandchildren() {
    crate::isolated::isolated!();
    set_timeout_secs("1");
    let tmp = tempfile::tempdir().unwrap();
    let pidfile = tmp.path().join("pid");
    let command = format!("true; sleep 100 & echo $! > {}; wait", pidfile.display());
    let value = interactive(tmp.path()).invoke(json!({"command": command})).await.expect("應移入背景");
    assert!(value["message"].as_str().unwrap().starts_with(MOVED));
    assert!(wait_until(|| pidfile.exists(), Duration::from_secs(10)).await);
    let pid: u32 = std::fs::read_to_string(&pidfile).unwrap().trim().parse().unwrap();
    let proc_path = PathBuf::from(format!("/proc/{pid}"));
    assert!(proc_path.exists(), "孫行程應仍在執行");
    tasks::stop_all().await;
    assert!(wait_until(|| !proc_path.exists(), Duration::from_secs(10)).await, "離開後孫行程仍在");
}

/// U5：前景執行中被取消（Ctrl-C 等同 future 被 drop）→ 命令停止；移入後取消其他命令不影響移入的命令。
#[tokio::test]
async fn u5_cancel_in_foreground_stops_and_cancel_after_move_does_not_affect() {
    crate::isolated::isolated!();
    let tmp = tempfile::tempdir().unwrap();
    let tool = interactive(tmp.path());

    // 前景（時限 30 秒，外層 500 毫秒取消）。
    let marker_fg = tmp.path().join("fg");
    let _ = tokio::time::timeout(
        Duration::from_millis(500),
        tool.invoke(json!({"command": format!("echo a; sleep 3; touch {}", marker_fg.display())})),
    )
    .await;
    tokio::time::sleep(Duration::from_secs(4)).await;
    assert!(!marker_fg.exists(), "取消後前景命令仍執行到最後");

    // 移入後取消另一個前景命令：已移入的命令照常完成。
    set_timeout_secs("1");
    let marker_bg = tmp.path().join("bg");
    let value = tool
        .invoke(json!({"command": format!("echo a; sleep 2; touch {}", marker_bg.display())}))
        .await
        .expect("應移入背景");
    assert!(value["message"].as_str().unwrap().starts_with(MOVED));
    let _ = tokio::time::timeout(Duration::from_millis(200), tool.invoke(json!({"command": "sleep 30"}))).await;
    assert!(wait_until(|| marker_bg.exists(), Duration::from_secs(10)).await, "移入後的命令被 Ctrl-C 影響");
    tasks::stop_all().await;
}

/// U9：`CLAUDE_CODE_DISABLE_BACKGROUND_TASKS=1` 時 schema 沒有 `run_in_background`；模型仍傳入時照前景執行。
#[tokio::test]
async fn u9_disabled_background_hides_param_and_runs_foreground() {
    crate::isolated::isolated!();
    let tmp = tempfile::tempdir().unwrap();
    let tool = interactive(tmp.path());
    // 對照：未停用時有此參數。
    assert!(tool.input_schema()["properties"].get("run_in_background").is_some());

    // SAFETY: 見 set_timeout_secs。
    unsafe { std::env::set_var("CLAUDE_CODE_DISABLE_BACKGROUND_TASKS", "1") };
    assert!(tool.input_schema()["properties"].get("run_in_background").is_none());
    let value = tool
        .invoke(json!({"command": "echo fg", "run_in_background": true}))
        .await
        .expect("前景執行應成功");
    assert!(value.get("task_id").is_none(), "{value}");
    assert_eq!(value["stdout"].as_str().unwrap().trim(), "fg");
    unsafe { std::env::remove_var("CLAUDE_CODE_DISABLE_BACKGROUND_TASKS") };
}
