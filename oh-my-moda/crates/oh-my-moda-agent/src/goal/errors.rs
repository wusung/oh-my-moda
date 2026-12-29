//! REQ-091 FR-091-09：goal 迴圈中回合失敗的錯誤分類。
//!
//! - 需人工修復（認證失敗、磁碟滿、credit 用盡、無法壓縮的 context overflow、
//!   模型不可用）→ 清除 goal，印 `Goal cleared after an unrecoverable error`。
//! - rate limit／usage limit／hook 終結回合 → goal 保留並暫停。
//! - 其他（暫時性）→ goal 保留並自動重試，上限 `GOAL_MAX_RETRIES` 次；
//!   `CLAUDE_CODE_GOAL_CHECKIN_MINUTES=0` 停用自動重試（直接暫停）。

use super::{drop_goal, GoalState};
use oh_my_moda_model::context_overflow::is_overflow_text;

/// 自動重試上限（FR-091-09）。
pub const GOAL_MAX_RETRIES: u32 = 3;

/// 錯誤類別。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GoalErrorKind {
    /// 需人工修復：清除 goal。
    Unrecoverable,
    /// rate limit／usage limit／hook 終結：暫停、goal 保留。
    Pause,
    /// 暫時性錯誤：可自動重試。
    Transient,
}

/// 依錯誤訊息分類（不分大小寫）。
/// 裁決 D-1：先用 is_overflow_text 判斷上下文超限，為真一律 Unrecoverable；
/// 只有壓縮後仍無法恢復，或自動壓縮關閉時，才清除 goal，不進入 3 次重試。
pub fn classify_error(message: &str) -> GoalErrorKind {
    if is_overflow_text(message) {
        return GoalErrorKind::Unrecoverable;
    }
    let m = message.to_lowercase();
    const UNRECOVERABLE: &[&str] = &[
        "401", "unauthorized", "authentication", "invalid api key", "invalid x-api-key",
        "api_key not set", "api key not set", "no space left", "enospc", "disk full",
        "credit", "insufficient_quota", "billing", "context_length_exceeded",
        "context length", "prompt is too long", "context window", "model_not_found",
        "model not found", "model unavailable",
        // 批次 3 新增（FR-310-08 / D-3）：壓縮後仍無法恢復的訊息。
        "context limit reached",
        "could not be reduced below the context limit",
    ];
    const PAUSE: &[&str] = &[
        "429", "rate limit", "rate_limit", "usage limit", "too many requests",
        "hook", "overloaded",
    ];
    if UNRECOVERABLE.iter().any(|k| m.contains(k)) {
        GoalErrorKind::Unrecoverable
    } else if PAUSE.iter().any(|k| m.contains(k)) {
        GoalErrorKind::Pause
    } else {
        GoalErrorKind::Transient
    }
}

/// 失敗回合之後的處置。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GoalErrorAction {
    /// goal 已清除；附訊息。
    Cleared(String),
    /// goal 保留、迴圈暫停交還控制；附訊息。
    Paused(String),
    /// goal 保留、以同一提示自動重試；附訊息。
    Retry(String),
}

/// 套用分類結果到 goal 狀態（僅在有 active goal 時呼叫）。
pub fn handle_round_error(goal: &mut Option<GoalState>, message: &str) -> Option<GoalErrorAction> {
    let g = goal.as_mut().filter(|g| g.is_active())?;
    let action = match classify_error(message) {
        GoalErrorKind::Unrecoverable => {
            drop_goal(goal);
            return Some(GoalErrorAction::Cleared(format!(
                "Goal cleared after an unrecoverable error: {message}. Run /goal again to continue."
            )));
        }
        GoalErrorKind::Transient
            if super::checkin::retries_enabled(g.checkin_minutes) && g.retries < GOAL_MAX_RETRIES =>
        {
            g.retries += 1;
            GoalErrorAction::Retry(format!(
                "Goal round failed: {message}. Retrying ({}/{GOAL_MAX_RETRIES})…",
                g.retries
            ))
        }
        _ => {
            g.retries = 0;
            GoalErrorAction::Paused(format!(
                "Goal paused: {message}. The goal is kept; send a prompt to resume."
            ))
        }
    };
    Some(action)
}

/// 回合成功後重設重試計數。
pub fn reset_retries(goal: &mut Option<GoalState>) {
    if let Some(g) = goal.as_mut() {
        g.retries = 0;
    }
}

#[cfg(test)]
mod tests;
