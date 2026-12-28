//! SA-191 第 1 段：Bash 工具 `run_in_background` 整合測試。
//!
//! 時限解析邏輯已在 `tool/bash/time_limit.rs` 的單元測試覆蓋；此處驗證
//! 背景執行立即回傳 task_id／輸出檔、輸出檔權限、裸模式拒絕、綁定會話
//! 後的路徑，以及離開時停止全部。

#![cfg(unix)]

use oh_my_moda_agent::agent::Agent;
use oh_my_moda_agent::tool::{BashTool, Tool};
use oh_my_moda_agent::tool::bash::tasks;
use oh_my_moda_config::settings::Settings;
use oh_my_moda_model::moda::ModaModel;
use serde_json::json;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::sync::Arc;
use std::time::{Duration, Instant};
use uuid::Uuid;
use tokio::io::AsyncReadExt as _;
use libc;

fn background_tool(tmp: &std::path::Path) -> BashTool {
    BashTool::new()
        .with_tasks_dir(tmp.to_path_buf())
        .with_unattended(true)
        .with_text_prompt(true)
}

/// 建立可用於測試的 Agent（不與模型通訊，僅驗證工具層行為）。
fn background_agent() -> Agent {
    let settings = Settings::default();
    let model = Arc::new(ModaModel::new("mock_endpoint".to_string(), None));
    Agent::new(model, Arc::new(settings))
}

/// 讀輸出檔內容，最多等待 `wait`；回傳是否曾出現 `expect`。（非同步，不阻塞 runtime）
async fn wait_for_output(output_file: &Path, expect: &str, wait: Duration) -> bool {
    let start = Instant::now();
    let mut interval = tokio::time::interval(Duration::from_millis(100));
    interval.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
    while Instant::now() - start < wait {
        interval.tick().await;
        if let Ok(mut f) = tokio::fs::File::open(output_file).await {
            let mut s = String::new();
            if f.read_to_string(&mut s).await.is_ok() && s.contains(expect) {
                return true;
            }
        }
    }
    false
}

fn file_mode_0o600(path: &Path) -> bool {
    fs::metadata(path)
        .map(|m| m.permissions().mode() & 0o777 == 0o600)
        .unwrap_or(false)
}

#[tokio::test]
async fn background_spawn_returns_task_id_and_output_file() {
    crate::isolated::isolated!();
    // T1 (AC-191-01)：背景執行立即回傳 task_id 與輸出檔；輸出檔權限 0600；
    // 之後輸出檔含命令輸出。
    let tmp = tempfile::tempdir().unwrap();
    let tool = background_tool(tmp.path());

    let start = Instant::now();
    let result = tool
        .invoke(json!({
            "command": "sleep 1; echo done",
            "run_in_background": true,
            "timeout": 5000,
        }))
        .await;
    let elapsed = start.elapsed();

    assert!(result.is_ok(), "expected ok, got {result:?}");
    let value = result.unwrap();
    let task_id = value.get("task_id").and_then(|v| v.as_str()).expect("task_id 缺失");
    assert!(!task_id.is_empty(), "task_id 不應為空");
    let output_file = value.get("output_file").and_then(|v| v.as_str()).expect("output_file 缺失");
    assert!(!output_file.is_empty(), "output_file 不應為空");

    // 工具應立即回傳（不等候 sleep 1 結束）。
    assert!(elapsed < Duration::from_secs(2), "elapsed: {elapsed:?}");

    // 輸出檔權限 0600。
    assert!(file_mode_0o600(Path::new(output_file)), "輸出檔應為 0600");

    // 之後輸出檔應含 done。
    assert!(
        wait_for_output(Path::new(output_file), "done\n", Duration::from_secs(5)).await,
        "輸出檔應包含 done"
    );
}

#[tokio::test]
async fn background_full_output_path_under_session() {
    crate::isolated::isolated!();
    // T1 補：bind_session 後，輸出檔在 <sessions_dir>/<id>/tasks/<task_id>.out（tasks 子目錄，非多一層）。
    let sessions_dir = tempfile::tempdir().unwrap();
    let session_id = Uuid::new_v4();
    let mut agent = background_agent();
    agent.bind_session(sessions_dir.path().to_path_buf(), &session_id);
    let bt = agent
        .tools
        .get("bash")
        .and_then(|t| t.as_any().downcast_ref::<BashTool>())
        .expect("bash tool should exist after bind_session");

    let result = bt
        .invoke(json!({"command": "echo hi", "run_in_background": true}))
        .await;
    assert!(result.is_ok(), "expected ok, got {result:?}");
    let value = result.unwrap();
    let output_file = value.get("output_file").and_then(|v| v.as_str()).expect("output_file 缺失");
    let expected_prefix = format!(
        "{}/tasks/",
        sessions_dir.path().join(session_id.to_string()).to_string_lossy()
    );
    assert!(
        output_file.starts_with(&expected_prefix),
        "output_file 應在 <sessions_dir>/<id>/tasks/ 下，實際: {output_file}"
    );
    assert!(file_mode_0o600(Path::new(output_file)), "輸出檔應為 0600");
}

#[tokio::test]
async fn background_stopped_after_timeout() {
    crate::isolated::isolated!();
    // T2 (AC-191-03)：純文字 -p 背景命令在時限被停止；輸出不應含 done，且行程確實停止。
    let tmp = tempfile::tempdir().unwrap();
    let tool = BashTool::new()
        .with_tasks_dir(tmp.path().to_path_buf())
        .with_unattended(true)
        .with_text_prompt(true);

    let result = tool
        .invoke(json!({
            "command": "echo $$; sleep 300",
            "run_in_background": true,
            "timeout": 300, // 300 ms 時限，驗證超時停止
        }))
        .await;
    assert!(result.is_ok(), "expected ok, got {result:?}");
    let value = result.unwrap();
    let task_id = value.get("task_id").and_then(|v| v.as_str()).expect("task_id 缺失");
    assert!(!task_id.is_empty(), "task_id 不應為空");
    let output_file = value.get("output_file").and_then(|v| v.as_str()).expect("output_file 缺失");
    assert!(!output_file.is_empty(), "output_file 不應為空");

    // 等待輸出檔寫入行程編號（echo $$ 立即輸出），並斷言大於 1。
    let mut pid_str = String::new();
    let start = Instant::now();
    while Instant::now() - start < Duration::from_secs(10) {
        if let Ok(content) = std::fs::read_to_string(Path::new(output_file)) {
            if let Some(line) = content.lines().next() {
                if let Ok(pid) = line.trim().parse::<i32>() {
                    assert!(pid > 1, "行程編號應大於 1，實際: {pid}");
                    pid_str = line.trim().to_string();
                    break;
                }
            }
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    let pid: i32 = pid_str.trim().parse().expect("應能從輸出檔讀出行程編號");

    // 最多等 10 秒，每 100 ms 用 signal 0 查詢行程是否仍在；應在超時後被停止。
    let mut last_alive = false;
    let start = Instant::now();
    while Instant::now() - start < Duration::from_secs(10) {
        last_alive = unsafe { libc::kill(pid, 0) == 0 };
        if !last_alive {
            break;
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    assert!(!last_alive, "行程 {pid} 應在時限後被停止");

    // 輸出檔不應包含 done（命令已超時停止，未執行到 echo）。
    let content = std::fs::read_to_string(Path::new(output_file)).unwrap_or_default();
    assert!(!content.contains("done"), "命令已超時停止，不應輸出 done");
}

#[tokio::test]
async fn background_grandchild_survives_shell_exit_then_stopped() {
    crate::isolated::isolated!();
    // shell 結束但孫行程（sleep 300）仍在同群組：stop_all 應能停止它們（T5）。
    let tmp = tempfile::tempdir().unwrap();
    let tool = background_tool(tmp.path());

    let result = tool
        .invoke(json!({
            "command": "sleep 300 & echo $!; exit 0",
            "run_in_background": true,
            "timeout": 600000,
        }))
        .await;
    assert!(result.is_ok(), "expected ok, got {result:?}");
    let value = result.unwrap();
    let _task_id = value.get("task_id").and_then(|v| v.as_str()).expect("task_id 缺失");
    let output_file = value.get("output_file").and_then(|v| v.as_str()).expect("output_file 缺失");
    assert!(!output_file.is_empty(), "output_file 不應為空");

    // 從輸出檔讀出 sleep 的行程編號，斷言大於 1，且此時仍在執行。
    let mut pid_str = String::new();
    let start = Instant::now();
    while Instant::now() - start < Duration::from_secs(10) {
        if let Ok(content) = std::fs::read_to_string(Path::new(output_file)) {
            if let Some(line) = content.lines().next() {
                if let Ok(pid) = line.trim().parse::<i32>() {
                    assert!(pid > 1, "孫行程編號應大於 1，實際: {pid}");
                    assert_eq!(unsafe { libc::kill(pid, 0) }, 0, "孫行程 {pid} 應尚在執行");
                    pid_str = line.trim().to_string();
                    break;
                }
            }
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    let pid: i32 = pid_str.trim().parse().expect("應能從輸出檔讀出孫行程編號");

    // 呼叫 stop_all 後，最多等 5 秒，斷言 signal 0 查不到該行程。保留 10 秒時間斷言。
    let start = Instant::now();
    tasks::stop_all().await;
    let elapsed = start.elapsed();
    assert!(
        elapsed < Duration::from_secs(10),
        "stop_all 應在 10 秒內完成，實際: {elapsed:?}"
    );

    let mut last_alive = true;
    let start = Instant::now();
    while Instant::now() - start < Duration::from_secs(5) {
        last_alive = unsafe { libc::kill(pid, 0) == 0 };
        if !last_alive {
            break;
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    assert!(!last_alive, "孫行程 {pid} 應在 stop_all 後停止");
}

#[tokio::test]
async fn background_rejected_in_bare_mode() {
    crate::isolated::isolated!();
    // T8 (裸模式)：run_in_background 被拒絕。
    let tool = BashTool::new().with_bare();
    let result = tool
        .invoke(json!({
            "command": "echo hi",
            "run_in_background": true,
        }))
        .await;
    assert!(result.is_err(), "expected error in bare mode, got {result:?}");
    let msg = result.unwrap_err().to_string();
    assert!(msg.contains("run_in_background"), "訊息應提及 run_in_background: {msg}");
}

#[tokio::test]
async fn bare_still_rejected_after_bind_session() {
    crate::isolated::isolated!();
    // lead 督導 12：真的綁定會話後，裸模式的 bash 仍拒絕 run_in_background；
    // bind_session 會以新 BashTool 取代舊的，bare 不得遺失。
    let sessions_dir = tempfile::tempdir().unwrap();
    let session_id = Uuid::new_v4();
    let mut agent = background_agent();
    // 預先放入裸模式的 bash tool，再綁定會話（模擬 bind_session 保留 bare）。
    agent
        .tools
        .insert("bash".to_string(), Arc::new(BashTool::new().with_bare()));
    agent.bind_session(sessions_dir.path().to_path_buf(), &session_id);
    let bt = agent
        .tools
        .get("bash")
        .and_then(|t| t.as_any().downcast_ref::<BashTool>())
        .expect("bash tool should exist after bind_session");

    let result = bt
        .invoke(json!({"command": "echo hi", "run_in_background": true}))
        .await;
    assert!(result.is_err(), "expected error in bare mode after bind, got {result:?}");
    let msg = result.unwrap_err().to_string();
    assert!(
        msg.contains("run_in_background"),
        "訊息應提及 run_in_background: {msg}"
    );
}
