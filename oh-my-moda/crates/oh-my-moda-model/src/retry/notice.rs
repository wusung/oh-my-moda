//! 重試提示：內容與回呼。顯示方式由上層決定（互動模式進度列或 stderr）。

use std::sync::OnceLock;
use std::time::Duration;

/// 開始等待重試時送出的提示。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RetryNotice {
    /// 原因，例 `HTTP 429`；不含端點回應本文。
    pub reason: String,
    /// 實際等待時間（已含 `Retry-After` 與抖動）。
    pub delay: Duration,
    /// 第幾次重試（1 起算）。
    pub attempt: u32,
    /// 以此原因計算，最多會到第幾次。
    pub max_attempts: u32,
}

impl RetryNotice {
    /// 以剩餘時間組成一行提示；秒數無條件進位。
    pub fn line(&self, remaining: Duration) -> String {
        let secs = remaining.as_millis().div_ceil(1000);
        format!("{} · retrying in {secs}s · attempt {}/{}", self.reason, self.attempt, self.max_attempts)
    }
}

type Notifier = Box<dyn Fn(&RetryNotice) + Send + Sync>;

static NOTIFIER: OnceLock<Notifier> = OnceLock::new();

/// 登記本程序的重試提示回呼（主對話、subagent 與輔助呼叫共用）；只有第一次登記有效。
pub fn set_notifier(notifier: impl Fn(&RetryNotice) + Send + Sync + 'static) {
    let _ = NOTIFIER.set(Box::new(notifier));
}

pub(super) fn send(notice: &RetryNotice) {
    if let Some(notifier) = NOTIFIER.get() {
        notifier(notice);
    }
}

#[cfg(test)]
mod tests;
