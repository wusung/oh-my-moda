//! 背景任務註冊表（FR-191-02、12；lead 裁決 4；NFR-191-01）。
//!
//! 記錄 task_id、command、description、started_at、狀態（running／exited／stopped）、
//! 結束碼、停止原因、輸出檔、啟動者與 cwd。靜態 `Mutex<Vec<Entry>>`，上限 100 筆，
//! 只淘汰最舊的已結束項目；100 筆全在執行時拒絕新命令。
//!
//! 與 `tool/bash/background.rs` 的既存 `TASKS` 用途不同（後者記錄命令結束後殘留行程），
//! 兩者不混用；`running_in(dir)` 由呼叫端同時查詢兩者。

use crate::tool::bash::proc_group;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::SystemTime;
use uuid::Uuid;

/// 註冊表上限（筆）。
const MAX_ENTRIES: usize = 100;
/// 單一輸出檔上限：1 GiB（超過停止該命令並記錄原因）。
pub(crate) const OUTPUT_LIMIT_BYTES: u64 = 1 << 30;

/// 啟動者：主對話或子代理。
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Starter {
    Main,
    Subagent(Uuid),
}

/// 任務狀態。
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Status {
    Running,
    Exited,
    Stopped,
}

/// 註冊表的一筆。
#[derive(Debug, Clone)]
pub(crate) struct Entry {
    pub task_id: String,
    /// 命令所在行程群組 id（spawn 時取得，停止時送訊號用）。
    pub pgid: u32,
    pub command: String,
    pub description: Option<String>,
    pub started_at: SystemTime,
    pub status: Status,
    pub exit_code: Option<i32>,
    pub stop_reason: Option<String>,
    pub output_file: PathBuf,
    pub cwd: PathBuf,
    pub starter: Starter,
    /// 是否已將到期/停止訊息注入模型請求（避免重複）。
    pub notified: bool,
}

/// 目前行程內的啟動者（預設 `Starter::Main`；子代理 scope 內設為 Subagent）。
tokio::task_local! {
    static STARTER: Starter;
}

/// 目前啟動者；子代理透過 `SubagentScope` 設定。
pub(crate) fn current_starter() -> Starter {
    STARTER.try_with(|s| s.clone()).unwrap_or(Starter::Main)
}

/// 在子代理 scope 內設定啟動者。
pub(crate) async fn with_subagent_starter<F: std::future::Future>(subagent_id: Uuid, fut: F) -> F::Output {
    STARTER.scope(Starter::Subagent(subagent_id), fut).await
}

/// 主會話註冊表。
static BACKGROUND_TASKS: Mutex<Vec<Entry>> = Mutex::new(Vec::new());

/// 登記一筆背景任務。100 筆全在執行時拒絕；僅在達上限時淘汰最舊的一筆已結束項目（裁決 4）。
pub(crate) fn register(entry: Entry) -> Result<(), String> {
    let mut tasks = BACKGROUND_TASKS.lock().unwrap_or_else(|e| e.into_inner());
    let running = tasks.iter().filter(|e| matches!(e.status, Status::Running)).count();
    if running >= MAX_ENTRIES {
        // 100 筆全在執行：嘗試淘汰最舊的已結束項目，否則拒絕。
        if let Some(pos) = tasks.iter().position(|e| !matches!(e.status, Status::Running)) {
            tasks.remove(pos);
        } else {
            return Err(format!("背景任務已達上限 {MAX_ENTRIES} 筆，全部在執行，拒絕新命令"));
        }
    } else if tasks.len() >= MAX_ENTRIES {
        // 總數已達 100 但 running < 100：淘汰最舊的已結束項目。
        if let Some(pos) = tasks.iter().position(|e| !matches!(e.status, Status::Running)) {
            tasks.remove(pos);
        }
    }
    tasks.push(entry);
    Ok(())
}

/// 產生新的 task_id（uuid）。
pub(crate) fn make_task_id() -> String {
    Uuid::new_v4().to_string()
}

/// 列出所有任務（已清理無效的行程群組）。
pub(crate) fn list() -> Vec<Entry> {
    let mut tasks = BACKGROUND_TASKS.lock().unwrap_or_else(|e| e.into_inner());
    tasks.retain(|e| match e.status {
        Status::Running => proc_group::is_running(e.pgid),
        _ => true,
    });
    tasks.clone()
}

/// 在 `dir` 內啟動且還在執行的任務（供 `background::running_in` 合併查詢）。
pub(crate) fn running_in(dir: &Path) -> Vec<Entry> {
    let tasks = BACKGROUND_TASKS.lock().unwrap_or_else(|e| e.into_inner());
    tasks
        .iter()
        .filter(|e| matches!(e.status, Status::Running))
        .filter(|e| e.cwd.starts_with(dir))
        .filter(|e| proc_group::is_running(e.pgid))
        .cloned()
        .collect()
}

/// 依 task_id 取得一筆。
pub(crate) fn entry(task_id: &str) -> Option<Entry> {
    let tasks = BACKGROUND_TASKS.lock().unwrap_or_else(|e| e.into_inner());
    tasks.iter().find(|e| e.task_id == task_id).cloned()
}

/// 停止指定任務（SIGTERM → 寬限 → SIGKILL，以行程群組為單位）。
/// `reason` 由呼叫端傳入（裁決 5；`/tasks` 為第 2 段）。
pub(crate) async fn stop(task_id: &str, reason: &str) -> Result<(), String> {
    let pgid = {
        let tasks = BACKGROUND_TASKS.lock().unwrap_or_else(|e| e.into_inner());
        match tasks.iter().find(|e| e.task_id == task_id) {
            Some(e) => e.pgid,
            None => return Err(format!("找不到背景任務 {task_id}")),
        }
    };

    proc_group::stop_group(pgid).await;

    let mut tasks = BACKGROUND_TASKS.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(e) = tasks.iter_mut().find(|e| e.task_id == task_id && matches!(e.status, Status::Running)) {
        e.status = Status::Stopped;
        e.stop_reason = Some(reason.to_string());
    }
    Ok(())
}

/// 標記任務已正常結束；只有 `Running` 可轉換，且只寫一次（裁決 10）。
pub(crate) fn mark_exited(task_id: &str, code: Option<i32>) {
    let mut tasks = BACKGROUND_TASKS.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(e) = tasks.iter_mut().find(|e| e.task_id == task_id && matches!(e.status, Status::Running)) {
        e.status = Status::Exited;
        e.exit_code = code;
    }
}

/// 標記任務被停止；只有 `Running` 可轉換，且只寫一次（裁決 10）。
pub(crate) fn mark_stopped(task_id: &str, reason: &str) {
    let mut tasks = BACKGROUND_TASKS.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(e) = tasks.iter_mut().find(|e| e.task_id == task_id && matches!(e.status, Status::Running)) {
        e.status = Status::Stopped;
        e.stop_reason = Some(reason.to_string());
    }
}

/// 標記任務已通知到期/停止訊息（loop_.rs 用，避免重複注入）。
pub(crate) fn mark_notified(task_id: &str) {
    let mut tasks = BACKGROUND_TASKS.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(e) = tasks.iter_mut().find(|e| e.task_id == task_id) {
        e.notified = true;
    }
}

/// 更新 entry 的 pgid（spawn 前以 pgid=0 先佔名額，spawn 後補填；lead 督導 7）。
pub(crate) fn set_pgid(task_id: &str, pgid: u32) {
    let mut tasks = BACKGROUND_TASKS.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(e) = tasks.iter_mut().find(|e| e.task_id == task_id) {
        e.pgid = pgid;
    }
}

/// 從註冊表移除一筆（spawn 失敗時釋放名額；lead 督導 7）。
pub(crate) fn remove_entry(task_id: &str) -> bool {
    let mut tasks = BACKGROUND_TASKS.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(pos) = tasks.iter().position(|e| e.task_id == task_id) {
        tasks.remove(pos);
        true
    } else {
        false
    }
}

/// 輸出檔所在目錄：`<session_dir>/tasks`（0700）。
pub(crate) fn tasks_dir(session_dir: &Path) -> PathBuf {
    session_dir.join("tasks")
}

/// 輸出檔路徑：`<session_dir>/tasks/<task-id>.out`。
pub(crate) fn output_path(session_dir: &Path, task_id: &str) -> PathBuf {
    tasks_dir(session_dir).join(format!("{task_id}.out"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_entry(task_id: &str, status: Status) -> Entry {
        Entry {
            task_id: task_id.to_string(),
            pgid: 1,
            command: format!("cmd {task_id}"),
            description: None,
            started_at: SystemTime::now(),
            status,
            exit_code: None,
            stop_reason: None,
            output_file: std::env::temp_dir().join(format!("{task_id}.out")),
            cwd: std::env::temp_dir(),
            starter: Starter::Main,
            notified: false,
        }
    }

    #[test]
    fn register_rejects_when_all_100_running() {
        // T7：100 筆全在執行時拒絕新命令。
        BACKGROUND_TASKS.lock().unwrap().clear();
        for i in 0..MAX_ENTRIES {
            assert!(register(make_entry(&format!("run-{i}"), Status::Running)).is_ok());
        }
        assert!(register(make_entry("extra", Status::Running)).is_err());
    }

    #[test]
    fn register_evicts_oldest_finished_when_full() {
        // T7：達上限時只淘汰最舊的一筆已結束項目。
        BACKGROUND_TASKS.lock().unwrap().clear();
        for i in 0..MAX_ENTRIES {
            if i < MAX_ENTRIES - 1 {
                assert!(register(make_entry(&format!("run-{i}"), Status::Running)).is_ok());
            } else {
                assert!(register(make_entry(&format!("run-{i}"), Status::Exited)).is_ok());
            }
        }
        // 最舊的一筆已結束項目被淘汰，新項目註冊成功。
        assert!(register(make_entry("new", Status::Running)).is_ok());
        let tasks = BACKGROUND_TASKS.lock().unwrap();
        assert_eq!(tasks.len(), MAX_ENTRIES);
        assert!(!tasks.iter().any(|e| e.task_id == "run-0"));
        assert!(tasks.iter().any(|e| e.task_id == "new"));
        drop(tasks);
    }

    #[test]
    fn mark_exited_and_stopped_only_from_running_once() {
        // 裁決 10：只有 Running 可轉換，且只寫一次。
        BACKGROUND_TASKS.lock().unwrap().clear();
        register(make_entry("t1", Status::Running));
        mark_exited("t1", Some(0));
        assert!(matches!(super::entry("t1").unwrap().status, Status::Exited));
        mark_exited("t1", Some(1)); // 已非 Running，應忽略
        assert!(matches!(super::entry("t1").unwrap().status, Status::Exited));
        assert_eq!(super::entry("t1").unwrap().exit_code, Some(0));
    }

    #[test]
    fn set_pgid_updates_entry() {
        // lead 督導 7：spawn 後補填 pgid。
        BACKGROUND_TASKS.lock().unwrap().clear();
        register(make_entry("t1", Status::Running));
        set_pgid("t1", 42);
        assert_eq!(super::entry("t1").unwrap().pgid, 42);
    }

    #[test]
    fn remove_entry_releases_slot() {
        // lead 督導 7：spawn 失敗時釋放名額。
        BACKGROUND_TASKS.lock().unwrap().clear();
        register(make_entry("t1", Status::Running));
        assert!(remove_entry("t1"));
        assert!(!super::entry("t1").is_some());
        assert!(!remove_entry("t1")); // 已不存在
    }
}

