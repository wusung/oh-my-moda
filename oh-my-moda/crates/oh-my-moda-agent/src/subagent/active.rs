//! 執行中的 agent 數量（模式列，REQ-315 FR-315-10）。

use super::{SubAgentStatus, SubagentManager};
use uuid::Uuid;

impl SubagentManager {
    /// 還沒終止、也還沒跑完的 agent 數量。
    ///
    /// 與 [`Self::list_subagents`] 不同，不處理訊息佇列：畫面更新執行緒會隨時呼叫，
    /// 不能取走 Agent 工具剛放進佇列的提示。
    pub fn active_count(&self) -> usize {
        let finished = self.finished.lock().map(|ids| ids.clone()).unwrap_or_default();
        let active = |agents: &std::collections::HashMap<Uuid, super::SubAgent>| {
            agents.values().filter(|a| a.status != SubAgentStatus::Terminated && !finished.contains(&a.id)).count()
        };
        self.subagents.lock().map(|agents| active(&agents)).unwrap_or_default()
    }

    /// Agent 工具執行期間持有；完成、失敗或中斷時不再計入 [`Self::active_count`]。登記的狀態不變。
    pub(crate) fn running(&self, id: Uuid) -> Running<'_> {
        Running { manager: self, id }
    }
}

pub(crate) struct Running<'a> {
    manager: &'a SubagentManager,
    id: Uuid,
}

impl Drop for Running<'_> {
    fn drop(&mut self) {
        if let Ok(mut finished) = self.manager.finished.lock() {
            finished.insert(self.id);
        }
    }
}

#[cfg(test)]
mod tests;
