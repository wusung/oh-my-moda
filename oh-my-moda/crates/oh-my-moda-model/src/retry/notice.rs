//! 重試提示：內容與回呼。顯示方式由上層決定（互動模式進度列或 stderr）。

use std::sync::OnceLock;
use std::time::Duration;

/// 失敗的嘗試在逾時前沒有收到回應標頭（D-110）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NoResponse {
    /// 該次嘗試等了多久。
    pub waited: Duration,
    /// 重試將等多久（讀取逾時設定值）。
    pub retry_wait: Duration,
}

/// 開始等待重試時送出的提示。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RetryNotice {
    /// 原因，例 `HTTP 429`；不含端點回應本文。
    pub reason: String,
    /// 實際等待時間（已含 `Retry-After` 與抖動）。
    pub delay: Duration,
    /// 第幾次重試（1 起算）。
    pub attempt: u32,
    /// 以此原因計算，最多會到第幾次。
    pub max_attempts: u32,
    /// 錯誤分類，例 `rate_limit`（FR-168-29 對應表）。
    pub error: &'static str,
    /// 失敗嘗試的 HTTP 狀態碼；沒有 HTTP 回應時為 `None`。
    pub error_status: Option<u16>,
    /// 未收到回應標頭就讀取逾時時，讀取逾時的設定值（D-110）。
    pub no_response: Option<NoResponse>,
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
static RECOVERY_NOTIFIER: OnceLock<Notifier> = OnceLock::new();

/// 登記本程序的重試提示回呼（主對話、subagent 與輔助呼叫共用）；只有第一次登記有效。
pub fn set_notifier(notifier: impl Fn(&RetryNotice) + Send + Sync + 'static) {
    let _ = NOTIFIER.set(Box::new(notifier));
}

/// 登記重試成功後的恢復回呼；只有第一次登記有效。
pub fn set_recovery_notifier(notifier: impl Fn(&RetryNotice) + Send + Sync + 'static) {
    let _ = RECOVERY_NOTIFIER.set(Box::new(notifier));
}

pub(super) fn send(notice: &RetryNotice) {
    if let Some(notifier) = NOTIFIER.get() {
        notifier(notice);
    }
}

/// 重試成功後送出恢復通知（僅在有登記回呼時呼叫）。
pub(super) fn send_recovery(notice: &RetryNotice) {
    if let Some(notifier) = RECOVERY_NOTIFIER.get() {
        notifier(notice);
    }
}

#[cfg(test)]
mod tests;
