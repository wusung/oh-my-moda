//! 子代理背景任務停止守護（SA-191 B-7、T4）。
//!
//! `SubagentRunGuard` 在子代理完成／失敗／中斷時停止其啟動的背景任務，
//! 主對話的不受影響。`with_subagent_starter` 由 `run_subagent` 呼叫端
//! 包住 `exec_agent.run()` future，讓子代理啟動的背景任務登記為
//! `Starter::Subagent(id)`。

use crate::tool::bash::tasks;
use uuid::Uuid;

/// Drop guard：子代理執行結束（完成／失敗／中斷）時停止其啟動的背景任務。
pub(crate) struct SubagentRunGuard {
    subagent_id: Uuid,
}

impl SubagentRunGuard {
    pub(crate) fn new(subagent_id: Uuid) -> Self {
        Self { subagent_id }
    }
}

impl Drop for SubagentRunGuard {
    fn drop(&mut self) {
        tasks::stop_subagent_tasks_sync(self.subagent_id);
    }
}
