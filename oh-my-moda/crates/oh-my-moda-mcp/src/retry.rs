//! 連線與探索的重試（REQ-319 FR-319-19、FR-319-20）。
//!
//! 只重試 HTTP 的暫時性失敗：連線被拒、逾時、5xx、429。判斷以有型別的 [`Transient`] 為準，
//! 不比對訊息文字。重試放在 pool 與探索路徑，不放進 `McpClient::connect`（健康檢查不重試）。
//! 可重試的錯誤在最後一次失敗時以 [`strip`] 還原，呼叫端看到的錯誤與原來相同。

use std::fmt;
use std::future::Future;
use std::time::Duration;

use anyhow::Result;
use chrono::{DateTime, Utc};
use oh_my_moda_config::debug;

/// 失敗後最多再試的次數（總共 4 次嘗試）。
pub(crate) const MAX_RETRIES: usize = 3;
/// 第 1、2、3 次重試前的等待（沒有 Retry-After 時）。
const BACKOFF: [Duration; MAX_RETRIES] = [Duration::from_secs(1), Duration::from_secs(2), Duration::from_secs(4)];
/// Retry-After 的上限。
pub(crate) const MAX_RETRY_AFTER: Duration = Duration::from_secs(30);

/// 暫時性失敗的原因。各呼叫端依 [`Policy`] 決定哪些原因要重試。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Cause {
    /// 連線被拒（尚未送出請求）。
    Connect,
    /// 請求送出後連線中斷，或回應沒有結束就關閉。
    Disconnect,
    /// 單次嘗試逾時（`initialize`）。
    Timeout,
    /// HTTP 5xx。
    Server,
    /// HTTP 429。
    RateLimited,
}

/// 哪些原因要重試。`Startup`：首次 `initialize`（FR-319-19）；`Discovery`：`tools/list`、`resources/list`（FR-319-20）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Policy {
    Startup,
    Discovery,
}

impl Policy {
    pub(crate) fn retries(self, cause: Cause) -> bool {
        match self {
            Self::Startup => matches!(cause, Cause::Connect | Cause::Timeout | Cause::Server | Cause::RateLimited),
            Self::Discovery => matches!(cause, Cause::Connect | Cause::Disconnect | Cause::Server),
        }
    }
}

/// 可重試的錯誤。顯示文字與內含的錯誤相同。
#[derive(Debug)]
pub(crate) struct Transient {
    pub(crate) cause: Cause,
    /// 429 的 Retry-After（已限制在 [`MAX_RETRY_AFTER`] 內）；沒有時為 None。
    pub(crate) retry_after: Option<Duration>,
    pub(crate) error: anyhow::Error,
}

impl fmt::Display for Transient {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(&self.error, f)
    }
}

impl std::error::Error for Transient {}

/// 把錯誤標記為暫時性失敗（原因 `cause`）。
pub(crate) fn transient(error: anyhow::Error, cause: Cause, retry_after: Option<Duration>) -> anyhow::Error {
    let retry_after = retry_after.map(|d| d.min(MAX_RETRY_AFTER));
    anyhow::Error::new(Transient { cause, retry_after, error })
}

/// 去掉可重試標記並回傳原錯誤；未標記的錯誤原樣回傳。
pub(crate) fn strip(error: anyhow::Error) -> anyhow::Error {
    match error.downcast::<Transient>() {
        Ok(transient) => transient.error,
        Err(error) => error,
    }
}

/// 執行 `op`。`policy` 允許的暫時性失敗最多再試 [`MAX_RETRIES`] 次，間隔 1、2、4 秒（429 用 Retry-After）。
/// 每次重試只寫 debug log；最後的失敗回傳去掉標記後的原錯誤。
pub(crate) async fn run<T, F, Fut>(what: &str, policy: Policy, mut op: F) -> Result<T>
where
    F: FnMut() -> Fut,
    Fut: Future<Output = Result<T>>,
{
    let mut attempt = 0;
    loop {
        let error = match op().await {
            Ok(value) => return Ok(value),
            Err(error) => error,
        };
        let retry_after = match error.downcast_ref::<Transient>() {
            Some(transient) if policy.retries(transient.cause) => transient.retry_after,
            _ => return Err(strip(error)),
        };
        if attempt == MAX_RETRIES {
            return Err(strip(error));
        }
        let wait = retry_after.unwrap_or(BACKOFF[attempt]);
        debug::log("mcp", format!("{what}: attempt {} failed, retrying in {} ms: {error:#}", attempt + 1, wait.as_millis()));
        tokio::time::sleep(wait).await;
        attempt += 1;
    }
}

/// `Retry-After` 的值：秒數或 HTTP 日期（RFC 2822 形式）。無法解析時為 None；日期已過去時為 0。
pub(crate) fn parse_retry_after(value: &str, now: DateTime<Utc>) -> Option<Duration> {
    let value = value.trim();
    if let Ok(seconds) = value.parse::<u64>() {
        return Some(Duration::from_secs(seconds));
    }
    let when = DateTime::parse_from_rfc2822(value).ok()?;
    let seconds = when.signed_duration_since(now).num_seconds().max(0);
    Some(Duration::from_secs(seconds as u64))
}

#[cfg(test)]
mod tests;
