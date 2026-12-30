//! 背景命令結束的通知（REQ-191 FR-191-13）。
//!
//! 每個命令只通知一次：取出與標記在同一次取得鎖之內完成。

use super::{Entry, Starter, Status, StopReason, BACKGROUND_TASKS};

/// 主對話的一筆背景命令已結束。
pub struct Finished {
    /// 顯示在畫面上的一行。
    pub summary: String,
    /// 送給模型的通知；命令屬於先前的對話時為 `None`。
    pub prompt: Option<String>,
}

/// `starter` 啟動的命令已結束而且還沒通知。因離開或子代理結束而停止的不通知。
fn due(entry: &Entry, starter: &Starter) -> bool {
    entry.starter == *starter
        && !entry.notified
        && matches!(entry.status, Status::Exited | Status::Stopped)
        && !matches!(entry.stop_reason, Some(StopReason::Leave | StopReason::SubagentEnd))
}

fn take(wanted: impl Fn(&Entry) -> bool) -> Vec<Entry> {
    let mut tasks = BACKGROUND_TASKS.lock().unwrap_or_else(|e| e.into_inner());
    let due = tasks.iter_mut().filter(|e| wanted(e));
    due.map(|e| {
        e.notified = true;
        e.clone()
    })
    .collect()
}

/// 取出要附在 `starter` 下一次請求的通知。先前對話的命令留給 [`take_main`] 顯示。
pub(crate) fn take_for_model(starter: &Starter) -> Vec<String> {
    take(|e| due(e, starter) && !e.detached).iter().map(prompt).collect()
}

/// 取出主對話所有已結束的命令，包括先前對話的。
pub fn take_main() -> Vec<Finished> {
    let finished = take(|e| due(e, &Starter::Main));
    finished.iter().map(|e| Finished { summary: summary(e, &describe(e)), prompt: (!e.detached).then(|| prompt(e)) }).collect()
}

/// 有結束的命令需要喚醒閒置的主對話。使用者自己停止的不喚醒，等下一次請求時一起送。
pub fn wakes_main() -> bool {
    let tasks = BACKGROUND_TASKS.lock().unwrap_or_else(|e| e.into_inner());
    tasks.iter().any(|e| due(e, &Starter::Main) && e.stop_reason != Some(StopReason::User))
}

/// 主對話有背景命令還在執行。
pub fn running_main() -> bool {
    let tasks = BACKGROUND_TASKS.lock().unwrap_or_else(|e| e.into_inner());
    tasks.iter().any(|e| e.starter == Starter::Main && matches!(e.status, Status::Running | Status::Stopping))
}

/// 切換對話：現有的命令之後只顯示結果，不送給模型。
pub fn detach_main() {
    let mut tasks = BACKGROUND_TASKS.lock().unwrap_or_else(|e| e.into_inner());
    tasks.iter_mut().filter(|e| e.starter == Starter::Main).for_each(|e| e.detached = true);
}

/// 描述；沒有時用命令第一行。一律一行。
fn describe(entry: &Entry) -> String {
    let text = entry.description.as_deref().unwrap_or_else(|| entry.command.lines().next().unwrap_or(""));
    text.replace(['\n', '\r'], " ")
}

fn summary(entry: &Entry, desc: &str) -> String {
    match (&entry.status, &entry.stop_reason, entry.exit_code) {
        (Status::Stopped, Some(reason), _) => reason.message(desc),
        (Status::Stopped, None, _) => format!("Background command \"{desc}\" was stopped"),
        (_, _, Some(0)) => format!("Background command \"{desc}\" completed (exit code 0)"),
        (_, _, Some(code)) => format!("Background command \"{desc}\" failed with exit code {code}"),
        (_, _, None) => format!("Background command \"{desc}\" was terminated by a signal"),
    }
}

/// 送給模型的通知。描述由模型撰寫：跳脫標籤字元，避免冒充標籤；跳脫 `@`，避免被當成檔案引用而附上內容。
fn prompt(entry: &Entry) -> String {
    let desc = describe(entry).replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('@', "&#64;");
    let status = match (&entry.status, entry.exit_code) {
        (Status::Stopped, _) => "killed",
        (_, Some(0)) => "completed",
        _ => "failed",
    };
    format!(
        "<task-notification>\n<task-id>{}</task-id>\n<output-file>{}</output-file>\n<status>{status}</status>\n<summary>{}</summary>\n</task-notification>",
        entry.task_id,
        entry.output_file.display(),
        summary(entry, &desc),
    )
}

#[cfg(test)]
mod tests;
