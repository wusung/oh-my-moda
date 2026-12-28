//! 子代理執行與背景任務停止守護（SA-191 B-7、T4）。
//!
//! 用 `with_subagent_starter` 包住 `exec_agent.run()`，讓子代理啟動的背景
//! 任務登記為 `Starter::Subagent(id)`；Drop guard 在子代理完成／失敗／
//! 中斷時停止其啟動的背景任務，主對話的不受影響。

use crate::agent::Agent;
use crate::tool::bash::tasks;
use crate::tool::worktree_access::state::scope_unit;
use anyhow::{Error, Result};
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
        let subagent_id = self.subagent_id;
        tasks::stop_subagent_tasks_sync(subagent_id);
    }
}

/// 執行子代理，結束時停止其啟動的背景任務。
/// D-284：子代理在自己的執行單元內，EnterWorktree 只改寫它自己的目錄與狀態。
/// D-293：深度 +1 的範圍包住整個子代理執行（錯誤與取消時自動還原）。
/// 子代理 future 放堆上（Box::pin），避免每層巢狀 future 把狀態內嵌進 invoke() 的堆疊框。
pub(crate) async fn run_subagent_with_guard(
    subagent_id: Uuid,
    exec_agent: Agent,
    queued_prompt: String,
) -> Result<String, Error> {
    let _guard = SubagentRunGuard::new(subagent_id);
    tasks::with_subagent_starter(subagent_id, async {
        let run = Box::pin(exec_agent.run(queued_prompt, None));
        let agent_output = crate::tool::agent::depth::scope_child(scope_unit(run)).await?;
        Ok::<_, Error>(agent_output)
    }).await
}
