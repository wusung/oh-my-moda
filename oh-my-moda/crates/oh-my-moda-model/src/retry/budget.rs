//! 單一請求的重試額度：總次數共用，部分錯誤另有較小的上限。

use super::Output;
use super::classify::FailureKind;

/// read timeout 每個請求最多重試次數：逾時重送時舊請求可能仍占用上游名額（FR-168-17）。
const READ_TIMEOUT_RETRIES: u32 = 1;
/// 只收到 thinking 後的重試次數（FR-168-18）。
const THINKING_RETRIES: u32 = 2;
/// 5xx／overloaded 且還有 fallback 模型時，同一模型的重試次數（FR-168-24）。
const SERVER_RETRIES_BEFORE_FALLBACK: u32 = 2;

/// 核准的一次重試。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Step {
    /// 第幾次重試（1 起算）。
    pub attempt: u32,
    /// 以此失敗原因計算，最多會到第幾次。
    pub max_attempts: u32,
}

pub(super) struct Budget {
    max_retries: u32,
    fallback_next: bool,
    used: u32,
    read_timeouts: u32,
    thinking: u32,
    server: u32,
}

impl Budget {
    pub fn new(max_retries: u32, fallback_next: bool) -> Self {
        Self { max_retries, fallback_next, used: 0, read_timeouts: 0, thinking: 0, server: 0 }
    }

    /// 已重試次數。
    pub fn used(&self) -> u32 {
        self.used
    }

    /// 取用一次重試；額度不足或已輸出內容時回 `None`。
    pub fn take(&mut self, kind: FailureKind, output: Output) -> Option<Step> {
        if output == Output::Started {
            return None;
        }
        // FR-168-27：部分文字但尚無區塊完成時，只有連線中斷可重送；
        // 伺服器錯誤與 read timeout 仍依 FR-168-18（不重送）。
        if output == Output::PartialText && kind != FailureKind::Connection {
            return None;
        }
        let read_timeout = kind == FailureKind::ReadTimeout;
        let server = kind == FailureKind::Server && self.fallback_next;
        let thinking = output == Output::Thinking;

        let mut left = self.max_retries.saturating_sub(self.used);
        for (applies, limit, used) in [
            (read_timeout, READ_TIMEOUT_RETRIES, self.read_timeouts),
            (server, SERVER_RETRIES_BEFORE_FALLBACK, self.server),
            (thinking, THINKING_RETRIES, self.thinking),
        ] {
            if applies {
                left = left.min(limit.saturating_sub(used));
            }
        }
        if left == 0 {
            return None;
        }
        let max_attempts = self.used + left;
        self.used += 1;
        self.read_timeouts += u32::from(read_timeout);
        self.server += u32::from(server);
        self.thinking += u32::from(thinking);
        Some(Step { attempt: self.used, max_attempts })
    }
}

#[cfg(test)]
mod tests;
