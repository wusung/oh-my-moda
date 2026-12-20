//! D-048：overloaded 重試策略。
//!
//! 只重試 overloaded：串流 `overloaded_error` 事件（尚未輸出任何文字／tool_use 前）
//! 或 HTTP 529／503。其他錯誤不重試。退避為 `base_delay * 2^attempt`（預設 1s、2s）。

use super::sse_error::StreamApiError;
use crate::error::HttpStatusError;
use std::time::Duration;

/// 重試策略；測試可把 `base_delay` 設為 0。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RetryPolicy {
    /// 首次失敗後最多再試幾次。
    pub max_retries: u32,
    /// 第一次重試前的等待；之後每次加倍。
    pub base_delay: Duration,
}

impl Default for RetryPolicy {
    fn default() -> Self {
        Self {
            max_retries: 2,
            base_delay: Duration::from_secs(1),
        }
    }
}

impl RetryPolicy {
    /// 第 `attempt` 次（0 起算）失敗後：可重試回等待時間，否則 `None`。
    pub fn next_delay(&self, attempt: u32, err: &anyhow::Error) -> Option<Duration> {
        if attempt >= self.max_retries || !is_retryable(err) {
            return None;
        }
        Some(self.base_delay.saturating_mul(1u32 << attempt.min(16)))
    }
}

/// overloaded 且尚未輸出內容（串流事件），或 HTTP 529／503。
pub fn is_retryable(err: &anyhow::Error) -> bool {
    if let Some(e) = err.downcast_ref::<StreamApiError>() {
        return e.is_overloaded() && !e.output_started;
    }
    if let Some(e) = err.downcast_ref::<HttpStatusError>() {
        return matches!(e.status, 503 | 529);
    }
    false
}

#[cfg(test)]
mod tests;
