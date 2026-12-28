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
        if let Some(pos) = tasks.iter().position(|e| !matches!(e.status, Status::Running)) {
            tasks.remove(pos);
        } else {
            return Err(format!("背景任務已達上限 {MAX_ENTRIES} 筆，全部在執行，拒絕新命令"));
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

/// 輸出檔所在目錄：`<session_dir>/tasks`（0700）。
pub(crate) fn tasks_dir(session_dir: &Path) -> PathBuf {
    session_dir.join("tasks")
}

/// 輸出檔路徑：`<session_dir>/tasks/<task-id>.out`。
pub(crate) fn output_path(session_dir: &Path, task_id: &str) -> PathBuf {
    tasks_dir(session_dir).join(format!("{task_id}.out"))
}

