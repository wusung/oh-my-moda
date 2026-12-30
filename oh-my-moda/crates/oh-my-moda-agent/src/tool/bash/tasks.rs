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
use std::time::{Duration, SystemTime};
use uuid::Uuid;

#[cfg(unix)]
use libc;
use tokio::runtime::Handle;

pub mod notice;
pub use notice::{has_finished_main, notification_text, running_main, take_finished};
pub(crate) use notice::background_notice_messages;

/// 等待 `Starter::Main` 的所有背景任務結束或到期（供 CLI `-p` 路徑用，由 `finish` 呼叫）。
/// 不設上限：每個任務到期由 `monitor_child` 處理，這裡等到沒有 `Main` 的 `Running`／`Stopping`
/// 為止；等待中 Ctrl-C 由 `cleanup.rs` 的訊號處理停止全部。
pub async fn wait_main_background_tasks() {
    loop {
        let running = BACKGROUND_TASKS
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .iter()
            .filter(|e| {
                matches!(e.status, Status::Running | Status::Stopping)
                    && e.starter == Starter::Main
            })
            .count();
        if running == 0 {
            return;
        }
        tokio::time::sleep(Duration::from_millis(200)).await;
    }
}

/// 註冊表上限（筆）。
const MAX_ENTRIES: usize = 100;
/// 單一輸出檔上限：1 GiB（超過停止該命令並記錄原因）。
pub(crate) const OUTPUT_LIMIT_BYTES: u64 = 1 << 30;

/// 啟動者：主對話或子代理。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Starter {
    Main,
    Subagent(Uuid),
}

/// 任務狀態。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Status {
    Running,
    /// 已送停止訊號，等待行程結束後確定為 Stopped（lead 督導 A-1）。
    Stopping,
    Exited,
    Stopped,
}

/// 停止原因（lead 督導 A-5：不以字串比對判斷訊息內容）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StopReason {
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
pub struct Entry {
    pub task_id: String,
    /// 命令所在行程群組 id（spawn 時取得，停止時送訊號用）。
    pub pgid: u32,
    /// 行程群組是否仍在（監控 task 確認群組清空時改為 false；避免誤殺重用 pgid 的無關行程）。
    pub group_alive: bool,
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
    /// 對話已切換，此項目只顯示不送模型（D-124）。
    pub detached: bool,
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

/// 回傳該任務的停止原因文字（`reason_str()`），供跨 crate 測試比對（doc hidden）。
#[doc(hidden)]
pub fn stop_reason_text(task_id: &str) -> Option<&'static str> {
    let tasks = BACKGROUND_TASKS.lock().unwrap_or_else(|e| e.into_inner());
    tasks
        .iter()
        .find(|e| e.task_id == task_id)
        .and_then(|e| e.stop_reason.as_ref().map(|r| r.reason_str()))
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
/// 只對執行中（`Running`／`Stopping`）的項目送訊號：取得 pgid 與檢查狀態在同一把鎖內完成。
/// 已結束的項目直接回 `Ok(())`，不送訊號（行程群組編號可能已被其他程式沿用）。
pub(crate) async fn stop(task_id: &str, reason: StopReason) -> Result<(), String> {
    let pgid = {
        let tasks = BACKGROUND_TASKS.lock().unwrap_or_else(|e| e.into_inner());
        match tasks.iter().find(|e| e.task_id == task_id) {
            Some(e) if matches!(e.status, Status::Running | Status::Stopping) => e.pgid,
            Some(_) => return Ok(()),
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
/// 狀態已是 `Stopping` 時保留原本的停止原因（不被後續原因覆寫）。
pub(crate) fn mark_stopped(task_id: &str, reason: StopReason) {
    let mut tasks = BACKGROUND_TASKS.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(e) = tasks.iter_mut().find(|e| e.task_id == task_id && matches!(e.status, Status::Running | Status::Stopping)) {
        e.status = Status::Stopped;
        if e.stop_reason.is_none() {
            e.stop_reason = Some(reason);
        }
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

/// 把主對話（Starter::Main）的所有項目標為已脫離。脫離的項目不送模型，
/// 僅在畫面摘要顯示（lead 裁導 A-3、D-124）。
pub fn detach_main() {
    let mut tasks = BACKGROUND_TASKS.lock().unwrap_or_else(|e| e.into_inner());
    for e in tasks.iter_mut() {
        if e.starter == Starter::Main {
            e.detached = true;
        }
    }
}

/// 更新 entry 的 pgid（spawn 前以 pgid=0 先佔名額，spawn 後補填；lead 督導 7）。
pub(crate) fn set_pgid(task_id: &str, pgid: u32) {
    let mut tasks = BACKGROUND_TASKS.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(e) = tasks.iter_mut().find(|e| e.task_id == task_id) {
        e.pgid = pgid;
    }
}

/// 設定群組是否仍在（監控 task 確認群組清空時改為 false；避免誤殺重用 pgid 的無關行程）。
pub(crate) fn set_group_alive(task_id: &str, alive: bool) {
    let mut tasks = BACKGROUND_TASKS.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(e) = tasks.iter_mut().find(|e| e.task_id == task_id) {
        e.group_alive = alive;
    }
}

/// 停止所有 Running/Stopping/Exited（但群組仍在）的背景任務（離開 ommd、互動離開、訊號等）。
/// 先全部標 Stopping＋原因、全部送 SIGTERM，共用一次 2 秒寬限，再送 SIGKILL；
/// 標記為 Stopped（Leave 原因）。涵蓋 shell 已結束但孫行程仍在同群組的情況（T5）。
pub async fn stop_all() {
    stop_matching(|_| true, StopReason::Leave).await;
}

/// 停止指定子代理啟動的所有背景任務（子代理完成／失敗／中斷時呼叫）。
/// 主對話（Starter::Main）的任務不受影響（lead 裁決 8、T4）。
pub(crate) async fn stop_subagent_tasks(agent_id: uuid::Uuid) {
    let target = Starter::Subagent(agent_id);
    stop_matching(move |e| e.starter == target, StopReason::SubagentEnd).await;
}

/// 同步停止指定子代理的所有背景任務（Drop guard 用，可能沒有 runtime）。
/// 有 runtime 時交給 `stop_subagent_tasks`（非同步 `stop_matching` 處理）；
/// 無 runtime 時只對 `Running`、`Stopping` 與 `Exited && group_alive` 送 SIGKILL，
/// 並呼叫 `mark_stopped`（已結束狀態不覆寫，只寫尚未寫入的 stop_reason）。
pub(crate) fn stop_subagent_tasks_sync(agent_id: Uuid) {
    let target = Starter::Subagent(agent_id);
    // 先標「停止中＋SubagentEnd」（只標 Running/Stopping，Exited 保持不變）。
    {
        let mut tasks = BACKGROUND_TASKS.lock().unwrap_or_else(|e| e.into_inner());
        for e in tasks.iter_mut() {
            if e.starter == target && matches!(e.status, Status::Running | Status::Stopping) {
                e.status = Status::Stopping;
                if e.stop_reason.is_none() {
                    e.stop_reason = Some(StopReason::SubagentEnd);
                }
            }
        }
    }
    // 收集 pgid：Running、Stopping，以及 Exited 但群組仍在的孫行程。
    let pgs: Vec<u32> = {
        let tasks = BACKGROUND_TASKS.lock().unwrap_or_else(|e| e.into_inner());
        tasks
            .iter()
            .filter(|e| {
                e.starter == target
                    && (matches!(e.status, Status::Running | Status::Stopping)
                        || (e.status == Status::Exited && e.group_alive))
            })
            .map(|e| e.pgid)
            .collect()
    };
    if pgs.is_empty() {
        return;
    }
    if let Ok(handle) = Handle::try_current() {
        // 有 runtime：交給 stop_matching 統一送訊號、寬限、SIGKILL、標記。
        handle.spawn(stop_subagent_tasks(agent_id));
    } else {
        // 無 runtime：直接 SIGKILL，再標記為 Stopped（不覆寫已有的 stop_reason）。
        #[cfg(unix)]
        {
            for &pgid in &pgs {
                proc_group::kill_tree_now(pgid);
            }
        }
        let mut tasks = BACKGROUND_TASKS.lock().unwrap_or_else(|e| e.into_inner());
        for e in tasks.iter_mut() {
            if e.starter == target && matches!(e.status, Status::Running | Status::Stopping) {
                e.status = Status::Stopped;
                if e.stop_reason.is_none() {
                    e.stop_reason = Some(StopReason::SubagentEnd);
                }
            }
        }
    }
}

/// 先全部標記 `Stopping`＋原因、全部送 SIGTERM，共用一次 2 秒寬限，再送 SIGKILL。
/// `pred` 決定哪些項目停止；原因由呼叫端傳入。
/// 只對 Running、Stopping，以及 Exited 但群組仍在的項目送訊號（避免誤殺重用 pgid 的無關行程）。
/// Exited 的狀態與結束碼只寫一次，不被此處覆寫（裁決 10）。
async fn stop_matching<F>(pred: F, reason: StopReason)
where
    F: Fn(&Entry) -> bool + Send + Sync,
{
    // 先全部標「停止中＋原因」（不逐一送訊號，避免監控 task 先寫成 Exited）。
    {
        let mut tasks = BACKGROUND_TASKS.lock().unwrap_or_else(|e| e.into_inner());
        for e in tasks.iter_mut() {
            if pred(e) && matches!(e.status, Status::Running | Status::Stopping) {
                e.status = Status::Stopping;
                if e.stop_reason.is_none() {
                    e.stop_reason = Some(reason.clone());
                }
            }
        }
    }
    // 收集 pgid（Running、Stopping，以及 Exited 但群組仍在的孫行程）。
    let pgs: Vec<u32> = {
        let tasks = BACKGROUND_TASKS.lock().unwrap_or_else(|e| e.into_inner());
        tasks
            .iter()
            .filter(|e| {
                pred(e)
                    && (matches!(e.status, Status::Running | Status::Stopping)
                        || (e.status == Status::Exited && e.group_alive))
            })
            .map(|e| e.pgid)
            .collect()
    };
    // 全部送 SIGTERM，共用一次 GRACE 等待，再送 SIGKILL。
    proc_group::stop_groups(&pgs).await;
    // 標記為 Stopped：只有 Running/Stopping 可轉換，Exited 保持不變且不補 stop_reason（裁決 10）。
    let mut tasks = BACKGROUND_TASKS.lock().unwrap_or_else(|e| e.into_inner());
    for e in tasks.iter_mut() {
        if pred(e) && matches!(e.status, Status::Running | Status::Stopping) {
            e.status = Status::Stopped;
            if e.stop_reason.is_none() {
                e.stop_reason = Some(reason.clone());
            }
        }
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

/// 測試專用鎖：會讀寫 `BACKGROUND_TASKS` 的測試開頭先取，避免並行測試互相清空全域註冊表。
#[cfg(test)]
pub(crate) static TEST_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

#[cfg(test)]
mod tests;

