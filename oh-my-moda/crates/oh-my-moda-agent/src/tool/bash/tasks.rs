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
    /// 已送停止訊號，等待行程結束後確定為 Stopped（lead 督導 A-1）。
    Stopping,
    Exited,
    Stopped,
}

/// 停止原因（lead 督導 A-5：不以字串比對判斷訊息內容）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum StopReason {
    /// 到達背景時限（lead 裁決 6 原文）。
    Timeout,
    /// 輸出超過 1 GiB 上限。
    OutputLimit,
    /// 子代理結束，停止其啟動的背景任務。
    SubagentEnd,
    /// 離開 ommd，停止全部背景任務。
    Leave,
    /// 使用者透過 /tasks 等介面要求停止（第 2 段）。
    User,
}

impl StopReason {
    /// 給模型的訊息文字（lead 裁決 6：到期用原文，其他原因各自不同）。
    pub(crate) fn message(&self, desc: &str) -> String {
        match self {
            StopReason::Timeout => format!("Background command \"{desc}\" was stopped after reaching its background time limit"),
            StopReason::OutputLimit => format!("Background command \"{desc}\" was stopped: output exceeded the 1 GiB limit"),
            StopReason::SubagentEnd => format!("Background command \"{desc}\" was stopped: subagent ended"),
            StopReason::Leave => format!("Background command \"{desc}\" was stopped: session left"),
            StopReason::User => format!("Background command \"{desc}\" was stopped by user"),
        }
    }

    /// 給 stop() / mark_* 使用的短原因字串。
    pub(crate) fn reason_str(&self) -> &'static str {
        match self {
            StopReason::Timeout => "背景命令達到時限，已停止",
            StopReason::OutputLimit => "輸出超過 1 GiB 上限，已停止命令",
            StopReason::SubagentEnd => "子代理已結束，背景任務已停止",
            StopReason::Leave => "離開 ommd，背景任務已停止",
            StopReason::User => "使用者要求停止背景任務",
        }
    }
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
    pub stop_reason: Option<StopReason>,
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
    // Stopping 已送訊號但行程未結束，仍算執行中（lead 督導 A-4）。
    let running = tasks
        .iter()
        .filter(|e| matches!(e.status, Status::Running | Status::Stopping))
        .count();
    if running >= MAX_ENTRIES {
        // 100 筆全在執行：嘗試淘汰最舊的已結束項目，否則拒絕。
        // 只淘汰已終止（Exited/Stopped）的項目，Running/Stopping 保留。
        if let Some(pos) = tasks.iter().position(|e| !matches!(e.status, Status::Running | Status::Stopping)) {
            tasks.remove(pos);
        } else {
            return Err(format!("背景任務已達上限 {MAX_ENTRIES} 筆，全部在執行，拒絕新命令"));
        }
    } else if tasks.len() >= MAX_ENTRIES {
        // 總數已達 100 但 running < 100：淘汰最舊的已結束項目。
        if let Some(pos) = tasks.iter().position(|e| !matches!(e.status, Status::Running | Status::Stopping)) {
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

/// 列出所有任務（只讀，不可刪除；lead 督導 A-2）。
pub(crate) fn list() -> Vec<Entry> {
    let tasks = BACKGROUND_TASKS.lock().unwrap_or_else(|e| e.into_inner());
    tasks.clone()
}

/// 在 `dir` 內啟動且還在執行的任務（供 `background::running_in` 合併查詢）。
pub(crate) fn running_in(dir: &Path) -> Vec<Entry> {
    let tasks = BACKGROUND_TASKS.lock().unwrap_or_else(|e| e.into_inner());
    tasks
        .iter()
        .filter(|e| matches!(e.status, Status::Running | Status::Stopping))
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
pub(crate) async fn stop(task_id: &str, reason: StopReason) -> Result<(), String> {
    let pgid = {
        let tasks = BACKGROUND_TASKS.lock().unwrap_or_else(|e| e.into_inner());
        match tasks.iter().find(|e| e.task_id == task_id) {
            Some(e) => e.pgid,
            None => return Err(format!("找不到背景任務 {task_id}")),
        }
    };

    // 先記「停止中＋原因」再送訊號（lead 督導 A-1）。
    {
        let mut tasks = BACKGROUND_TASKS.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(e) = tasks.iter_mut().find(|e| e.task_id == task_id && matches!(e.status, Status::Running)) {
            e.status = Status::Stopping;
            e.stop_reason = Some(reason.clone());
        }
    }

    proc_group::stop_group(pgid).await;

    let mut tasks = BACKGROUND_TASKS.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(e) = tasks.iter_mut().find(|e| e.task_id == task_id && matches!(e.status, Status::Running | Status::Stopping)) {
        e.status = Status::Stopped;
        e.stop_reason = Some(reason);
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

/// 標記任務被停止；只有 `Running`/`Stopping` 可轉換，且只寫一次（裁決 10）。
pub(crate) fn mark_stopped(task_id: &str, reason: StopReason) {
    let mut tasks = BACKGROUND_TASKS.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(e) = tasks.iter_mut().find(|e| e.task_id == task_id && matches!(e.status, Status::Running | Status::Stopping)) {
        e.status = Status::Stopped;
        e.stop_reason = Some(reason);
    }
}

/// 先在註冊表記下「停止中＋原因」再送訊號，結束時依該原因寫成 `Stopped`（lead 督導 A-1）。
pub(crate) fn mark_stopping(task_id: &str, reason: StopReason) {
    let mut tasks = BACKGROUND_TASKS.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(e) = tasks.iter_mut().find(|e| e.task_id == task_id && matches!(e.status, Status::Running)) {
        e.status = Status::Stopping;
        e.stop_reason = Some(reason);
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
mod tests;

