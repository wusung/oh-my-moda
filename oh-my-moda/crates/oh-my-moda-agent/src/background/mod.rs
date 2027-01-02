//! 背景項目註冊表（MCP 呼叫、子代理），與行程型背景命令（`tasks.rs`）合併對外。
//!
//! 每個函式都先查 `tasks`，再查 `jobs`。MCP 事件訂閱（`SUBSCRIPTIONS`）不併入：
//! 它是長期串流，沒有完成的概念。

pub mod context;
pub mod jobs;
pub mod notice;

use std::time::Duration;

use crate::tool::bash::tasks as tasks;
use crate::tool::bash::tasks::{Entry, Finished, Starter, StopReason};
use crate::tool::bash::tasks::Status;
use self::jobs::Job;
use uuid::Uuid;

/// 背景項目：行程型命令或非行程工作。
pub enum Item {
    Command(Entry),
    Job(Job),
}

/// 主對話的一筆已結束背景項目需要喚醒主對話。
pub fn wakes_main() -> bool {
    tasks::wakes_main() || jobs::wakes_main()
}

/// 主對話有背景項目還在執行。
pub fn running_main() -> bool {
    tasks::running_main() || jobs::running_main()
}

/// 取出主對話所有已結束的項目（含先前對話的）。
pub fn take_main() -> Vec<Finished> {
    let mut finished = tasks::take_main();
    finished.extend(jobs::take_main().into_iter().map(|j| Finished {
        summary: notice::text(&j),
        prompt: None,
    }));
    finished
}

/// 取出要附在 `starter` 下一次請求的通知。
pub(crate) fn take_for_model(starter: &Starter) -> Vec<String> {
    let mut notices = tasks::take_for_model(starter);
    notices.extend(jobs::take_for_model(starter));
    notices
}

/// 切換對話：現有的項目之後只顯示結果，不送給模型。
pub fn detach_main() {
    tasks::detach_main();
    jobs::detach_main();
}

/// 停止所有 Running/Stopping 的背景項目。
pub async fn stop_all() {
    tasks::stop_all().await;
    jobs::stop_all().await;
}

/// 停止指定子代理擁有的所有背景項目。
pub(crate) async fn stop_owned_by(agent: Uuid) {
    tasks::stop_subagent_tasks(agent).await;
    jobs::stop_owned_by(agent).await;
}

/// 同步停止指定子代理擁有的所有背景項目（供 Drop guard 用，可能沒有 runtime）。
/// 既存行為：子代理結束時，其啟動的行程型背景命令（`tasks::BACKGROUND_TASKS`）
/// 與非行程工作（`jobs`）都必須停止；主對話（`Starter::Main`）不受影響（lead 裁導 B-7、T4）。
pub(crate) fn stop_owned_by_sync(agent: Uuid) {
    tasks::stop_subagent_tasks_sync(agent);
    jobs::stop_owned_by_sync(agent);
}

/// 等待 `starter` 的任一已記錄執行中項目結束，或已無執行中的項目。
pub async fn wait_change(starter: &Starter) {
    // 進入時記下目前執行中的項目 id；其中任一個離開 Running/Stopping，或集合為空，才返回。
    // 這樣避免「進入前已有一個項目結束」導致立即返回，造成呼叫端忙迴圈。
    let tasks_running_ids: Vec<String> = tasks::list()
        .iter()
        .filter(|e| e.starter == *starter && matches!(e.status, Status::Running | Status::Stopping))
        .map(|e| e.task_id.clone())
        .collect();
    let jobs_running_ids: Vec<String> = jobs::list()
        .iter()
        .filter(|j| j.starter == *starter && matches!(j.state, jobs::State::Running | jobs::State::Stopping(_)))
        .map(|j| j.id.clone())
        .collect();

    if tasks_running_ids.is_empty() && jobs_running_ids.is_empty() {
        return;
    }

    loop {
        let tasks_still = tasks::list()
            .iter()
            .any(|e| tasks_running_ids.iter().any(|id| e.task_id == *id) && matches!(e.status, Status::Running | Status::Stopping));
        let jobs_still = jobs::list()
            .iter()
            .any(|j| jobs_running_ids.iter().any(|id| j.id == *id) && matches!(j.state, jobs::State::Running | jobs::State::Stopping(_)));
        if !tasks_still && !jobs_still {
            return;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
}

/// 列出所有項目。
pub fn list() -> Vec<Item> {
    let mut items: Vec<Item> = tasks::list().into_iter().map(Item::Command).collect();
    items.extend(jobs::list().into_iter().map(Item::Job));
    items
}

/// 停止指定項目。先查 `tasks`，再查 `jobs`。
pub async fn stop(id: &str, reason: StopReason) -> Result<Stopped, StopError> {
    if let Ok(()) = tasks::stop(id, reason.clone()).await {
        return Ok(Stopped { id: id.to_string(), reason });
    }
    if let Ok(()) = jobs::stop(id, reason.clone()).await {
        return Ok(Stopped { id: id.to_string(), reason });
    }
    Err(StopError::NotFound)
}

/// 停止的結果。
#[derive(Debug, Clone)]
pub struct Stopped {
    pub id: String,
    pub reason: StopReason,
}

/// 停止錯誤。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StopError {
    NotFound,
}

#[cfg(test)]
mod tests;
