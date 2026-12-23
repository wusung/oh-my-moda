//! 模式列的內容（REQ-315 FR-315-10）：每次重畫時依目前的權限模式與 agent 數量產生，
//! 回合中切換模式、agent 增減時不必等到下一次提示框。

use crate::{dialogue, render};
use oh_my_moda_agent::plan_mode::PlanModeState;
use oh_my_moda_agent::subagent::SubagentManager;
use std::sync::{Arc, Mutex, PoisonError};

static SOURCE: Mutex<Option<Source>> = Mutex::new(None);

struct Source {
    mode: PlanModeState,
    agents: Arc<SubagentManager>,
    /// 接在最後的 goal 狀態，顯示提示框時取得。
    goal: Option<String>,
}

/// 設定模式列的來源，回傳閒置時的模式列。
pub fn track(mode: PlanModeState, agents: Arc<SubagentManager>, goal: Option<String>) -> String {
    let source = Source { mode, agents, goal };
    let row = source.row(false);
    *SOURCE.lock().unwrap_or_else(PoisonError::into_inner) = Some(source);
    row
}

/// 目前的模式列；`working`＝按 Esc 可以中斷。還沒有來源時為 `None`。
pub(super) fn current(working: bool) -> Option<String> {
    SOURCE.lock().unwrap_or_else(PoisonError::into_inner).as_ref().map(|source| source.row(working))
}

impl Source {
    fn row(&self, working: bool) -> String {
        let mode = self.mode.get();
        let mut row = render::fixed_bottom_status(mode, self.agents.active_count(), working);
        if let Some(goal) = &self.goal {
            row.push_str("  ");
            row.push_str(goal);
        }
        dialogue::mode_row(mode, &row, dialogue::depth())
    }
}
