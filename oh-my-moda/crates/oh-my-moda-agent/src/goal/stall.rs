//! REQ-091 FR-091-08：卡死保護。
//!
//! 連續 `GOAL_STALL_ROUNDS` 個回合沒有任何 tool use → 停止自動迴圈、印警告、
//! 交還控制；goal 保留，使用者下一個 prompt 後恢復評估。

use super::GoalState;
use crate::history::HistoryEntry;

/// 連續無 tool use 回合數門檻。
pub const GOAL_STALL_ROUNDS: u32 = 3;

/// 對話中累計的工具呼叫數。
pub fn count_tool_calls(entries: &[HistoryEntry]) -> usize {
    entries
        .iter()
        .map(|e| match e {
            HistoryEntry::Assistant { tool_calls, .. } => tool_calls.len(),
            _ => 0,
        })
        .sum()
}

/// 記錄一個回合結束時的累計工具呼叫數；回傳 true 表示已達卡死門檻
/// （此時計數歸零，下一個使用者 prompt 重新起算）。
/// `total` 為 None（無法得知對話）時不判定卡死。
pub fn note_round(g: &mut GoalState, total: Option<usize>) -> bool {
    let Some(total) = total else { return false };
    let used_tools = g.last_tool_calls.is_none_or(|prev| total > prev);
    g.last_tool_calls = Some(total);
    if used_tools {
        g.idle_rounds = 0;
        return false;
    }
    g.idle_rounds += 1;
    if g.idle_rounds >= GOAL_STALL_ROUNDS {
        g.idle_rounds = 0;
        return true;
    }
    false
}

/// 卡死警告訊息。
pub fn stall_warning() -> String {
    format!(
        "Warning: /goal stopped after {GOAL_STALL_ROUNDS} consecutive rounds without tool use. \
         The goal is kept; send a prompt to resume."
    )
}

#[cfg(test)]
mod tests;
