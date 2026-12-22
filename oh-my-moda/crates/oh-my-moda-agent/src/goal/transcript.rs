//! REQ-091 FR-091-03／AC-091-01／AC-091-06：goal 事件寫入 session transcript。
//!
//! transcript 檔＝`<session-id>.messages.jsonl`（Claude Code 的 transcript 也是
//! session JSONL）。goal 事件以 `{"type":"goal", ...}` 一行附加：
//! `read_history` 遇到未知 `type` 會略過，所以不影響對話注入與其他讀取方。
//!
//! 每筆事件帶事件後的完整 `GoalState`（清除時為 `null`）。`--resume`／
//! `--continue` 以最後一筆 goal 事件還原：active goal 還原為 active、計時歸零；
//! 已達成／失敗的紀錄照原樣保留（`/goal` 仍可顯示達成紀錄，FR-091-05）。

use super::{now_unix, GoalState, GoalStatus};
use crate::history::HistoryRecorder;
use serde::{Deserialize, Serialize};
use std::io::BufRead;
use std::path::Path;

/// transcript 行的 `type` 值。
pub const GOAL_RECORD_TYPE: &str = "goal";

/// goal 事件種類。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GoalEvent {
    /// `/goal <condition>` 設定（或取代）goal。
    Set,
    /// 評估結果 Not yet met（回合數、token、最近理由更新）。
    NotYetMet,
    /// 評估結果 Met：achieved。
    Achieved,
    /// 評估結果 Impossible：failed＋理由。
    Failed,
    /// 使用者清除、`/clear`，或不可恢復錯誤清除。
    Cleared,
}

/// transcript 中的一筆 goal 事件。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GoalRecord {
    #[serde(rename = "type")]
    pub kind: String,
    pub event: GoalEvent,
    pub condition: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    pub timestamp: u64,
    /// 事件後的 goal 狀態；`None`＝已清除。
    pub state: Option<GoalState>,
}

/// 評估之後依 goal 狀態對應的事件（無 goal 時 None）。
pub fn event_after_evaluation(goal: &Option<GoalState>) -> Option<GoalEvent> {
    goal.as_ref().map(|g| match g.status {
        GoalStatus::Active => GoalEvent::NotYetMet,
        GoalStatus::Met => GoalEvent::Achieved,
        GoalStatus::Impossible | GoalStatus::Failed => GoalEvent::Failed,
    })
}

/// 建立一筆事件紀錄。
pub fn build_record(event: GoalEvent, condition: &str, reason: Option<String>, goal: &Option<GoalState>) -> GoalRecord {
    GoalRecord {
        kind: GOAL_RECORD_TYPE.to_string(),
        event,
        condition: condition.to_string(),
        reason,
        timestamp: now_unix(),
        state: goal.clone(),
    }
}

/// 把事件附加到 transcript；無 recorder（未持久化 session）時不做事。
pub fn record(
    recorder: Option<&HistoryRecorder>,
    event: GoalEvent,
    condition: &str,
    reason: Option<String>,
    goal: &Option<GoalState>,
) {
    let Some(rec) = recorder else { return };
    if let Ok(value) = serde_json::to_value(build_record(event, condition, reason, goal)) {
        rec.record_raw(&value);
    }
}

/// 從 transcript 行中找最後一筆 goal 事件，回傳要還原的狀態。
pub fn restore_from_lines<I: IntoIterator<Item = String>>(lines: I) -> Option<GoalState> {
    let last = lines
        .into_iter()
        .filter_map(|line| serde_json::from_str::<GoalRecord>(line.trim()).ok())
        .filter(|r| r.kind == GOAL_RECORD_TYPE)
        .last()?;
    last.state.map(resumed)
}

/// 讀 transcript 檔還原 goal（檔案不存在或讀取失敗時 None）。
pub fn restore(path: &Path) -> Option<GoalState> {
    let f = std::fs::File::open(path).ok()?;
    restore_from_lines(std::io::BufReader::new(f).lines().map_while(Result::ok))
}

/// resume 時的狀態調整：active goal 計時歸零，並重設只對單次執行有意義的
/// 計數（卡死保護、重試、背景等待）；已解決的紀錄不變。
pub fn resumed(mut g: GoalState) -> GoalState {
    if g.is_active() {
        g.started_at = now_unix();
        g.idle_rounds = 0;
        g.last_tool_calls = None;
        g.retries = 0;
        g.waiting_since = None;
    }
    g
}

#[cfg(test)]
mod tests;
