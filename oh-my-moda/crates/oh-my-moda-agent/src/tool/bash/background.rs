//! 命令正常結束後仍在執行的行程，例如 `server >/dev/null 2>&1 &`（REQ-189 FR-189-26，D-249）。
//!
//! 以行程群組判斷，只查詢，不影響那些行程。脫離群組（`setsid`）或在沙箱內的不在此列：
//! 沙箱結束時，其中的行程已全部終止。

use super::proc_group;
use super::tasks;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

/// 顯示的命令長度上限（字元）。
const MAX_SHOWN: usize = 80;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Task {
    group: u32,
    /// 啟動命令時的工作目錄。
    cwd: PathBuf,
    command: String,
}

impl Task {
    /// 命令的第一行，過長時截斷。
    pub fn shown(&self) -> String {
        let line = self.command.lines().map(str::trim).find(|l| !l.is_empty()).unwrap_or_default();
        crate::tool_render::truncate_chars(line, MAX_SHOWN)
    }
}

/// 主會話與子代理都在同一個行程內，共用一份。
static TASKS: Mutex<Vec<Task>> = Mutex::new(Vec::new());

/// 命令已結束；它的行程群組 `group` 還有行程時記下來。
pub(super) fn note(group: Option<u32>, cwd: Option<PathBuf>, command: &str) {
    let mut tasks = TASKS.lock().unwrap_or_else(|e| e.into_inner());
    tasks.retain(|task| proc_group::is_running(task.group));
    if let (Some(group), Some(cwd)) = (group.filter(|g| proc_group::is_running(*g)), cwd) {
        tasks.push(Task { group, cwd, command: command.to_string() });
    }
}

/// 在 `dir` 內啟動、還在執行的任務。併入 `tasks::running_in`（lead 督導 9），
/// 成為背景任務的統一查詢入口；兩個註冊表不用途不同，不混用。
pub(crate) fn running_in(dir: &Path) -> Vec<Task> {
    let mut tasks_list = TASKS.lock().unwrap_or_else(|e| e.into_inner());
    tasks_list.retain(|task| proc_group::is_running(task.group));
    let mut result: Vec<Task> = tasks_list
        .iter()
        .filter(|task| task.cwd.starts_with(dir))
        .cloned()
        .collect();
    drop(tasks_list);

    // 併入 tasks::BACKGROUND_TASKS（SA-191 背景任務註冊表）。
    for entry in tasks::running_in(dir) {
        result.push(Task {
            group: entry.pgid,
            cwd: entry.cwd.clone(),
            command: entry.command.clone(),
        });
    }
    result
}

#[cfg(all(test, unix))]
mod tests;
