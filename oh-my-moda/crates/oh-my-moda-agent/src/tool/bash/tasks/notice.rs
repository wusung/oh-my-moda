//! 背景任務完成通知（SA-191；lead 裁導 A）。
//!
//! 在主對話下一次模型請求前，把已結束／已停止的背景任務以
//! `<task-notification>` 注入使用者訊息，並記入會話紀錄。

use super::{Entry, Starter, Status, StopReason};
use crate::history::HistoryEntry;
use oh_my_moda_model::traits::Generation;

use super::BACKGROUND_TASKS;

/// 在同一次取得鎖之內，取出啟動器為 `starter`、狀態為 `Exited`／`Stopped`、
/// 且 `notified == false` 的項目，並標為已通知（避免重複注入）。
/// 不可先 `list()` 再逐筆 `mark_notified`。
pub fn take_finished(starter: Starter) -> Vec<Entry> {
    let mut tasks = BACKGROUND_TASKS.lock().unwrap_or_else(|e| e.into_inner());
    let mut finished = Vec::new();
    for e in tasks.iter_mut() {
        if e.starter == starter
            && !e.notified
            && matches!(e.status, Status::Exited | Status::Stopped)
        {
            e.notified = true;
            finished.push(e.clone());
        }
    }
    finished
}

/// 主對話是否有可喚醒的已完成背景任務。
/// 排除 `User`、`Leave` 停止原因，以及已脫離（detached）的項目。
pub fn has_finished_main() -> bool {
    let tasks = BACKGROUND_TASKS.lock().unwrap_or_else(|e| e.into_inner());
    tasks.iter().any(|e| {
        e.starter == Starter::Main
            && !e.notified
            && !e.detached
            && matches!(e.status, Status::Exited | Status::Stopped)
            && !matches!(
                e.stop_reason,
                Some(StopReason::User) | Some(StopReason::Leave)
            )
    })
}

/// 主對話是否有 `Running`／`Stopping` 的背景任務。
pub fn running_main() -> bool {
    let tasks = BACKGROUND_TASKS.lock().unwrap_or_else(|e| e.into_inner());
    tasks
        .iter()
        .any(|e| e.starter == Starter::Main && matches!(e.status, Status::Running | Status::Stopping))
}

/// 為單一已完成的背景任務建構 `<task-notification>` 文字。
/// 描述沒有時用命令第一行；把換行換成空白，`<`、`>`、`&` 轉義。
pub fn notification_text(entry: &Entry) -> String {
    let desc = entry.description.as_deref().unwrap_or_else(|| {
        entry.command.lines().next().unwrap_or("")
    });
    let desc = desc
        .replace(['\n', '\r'], " ")
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;");

    let (status, summary) = match entry.status {
        Status::Exited => match entry.exit_code {
            Some(0) => (
                "completed",
                format!("Background command \"{desc}\" completed (exit code 0)"),
            ),
            Some(n) => (
                "failed",
                format!("Background command \"{desc}\" failed with exit code {n}"),
            ),
            None => (
                "failed",
                format!("Background command \"{desc}\" was terminated by a signal"),
            ),
        },
        Status::Stopped => (
            "killed",
            entry
                .stop_reason
                .as_ref()
                .map(|r| r.message(&desc))
                .unwrap_or_else(|| format!("Background command \"{desc}\" was stopped")),
        ),
        _ => unreachable!("take_finished 只回傳 Exited／Stopped"),
    };

    format!(
        "<task-notification>\n<task-id>{}</task-id>\n<output-file>{}</output-file>\n<status>{}</status>\n<summary>{}</summary>\n</task-notification>",
        entry.task_id,
        entry.output_file.display(),
        status,
        summary
    )
}

/// 產生主對話的背景任務通知 `Generation` 列表（不含已脫離項目）。
pub(crate) fn background_notice_messages() -> Vec<Generation> {
    let finished = take_finished(Starter::Main);
    finished
        .into_iter()
        .filter(|e| !e.detached)
        .map(|e| {
            let text = notification_text(&e);
            HistoryEntry::Injected { text }.to_generation()
        })
        .collect()
}

#[cfg(test)]
mod tests;
