//! 未啟用 watchdog 時的預設重試（REQ-168 B 節；D-106）。
//!
//! anthropic 與 moda 兩條請求路徑共用同一個重試迴圈 [`Retrier::run`]：
//! - [`classify`]：哪些錯誤可重試（FR-168-17、19、20）；
//! - [`budget`]：各類錯誤還能重試幾次（FR-168-16、17、18、24）；
//! - [`policy`]：次數設定與退避（FR-168-16、21、22）；
//! - [`notice`]：重試提示的內容與回呼（FR-168-23；本 crate 不直接印出）；
//! - [`timer`]：等待與亂數，測試可注入。

mod budget;
mod classify;
mod notice;
mod policy;
mod timer;

pub use notice::{NoResponse, RetryNotice, set_notifier, set_recovery_notifier};
pub use policy::{DEFAULT_MAX_RETRIES, MAX_RETRIES_CAP, MAX_RETRIES_ENV, RetryPolicy, max_retries_from_env, parse_max_retries};
pub use timer::{RetryTimer, SystemTimer};

use async_trait::async_trait;
use budget::Budget;
use classify::{FailureKind, category, classify, header_timeout, reason, retry_after_secs};
use std::sync::Arc;
use std::time::Instant;
use crate::traits::Generation;

/// `Retry-After` 超過這個秒數就停止重試（官方值，FR-168-22）。
const RETRY_AFTER_LIMIT_SECS: u64 = 60;

/// 失敗當下已收到多少回應（FR-168-18）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Output {
    /// 尚未收到內容（非串流請求完整解析前一律屬此）。
    None,
    /// 只收到 thinking。
    Thinking,
    /// 已收到部分文字或部分 tool_use，但尚無任何區塊完成：連線中斷可重送（FR-168-27）。
    PartialText,
    /// 已有區塊完成（文字、thinking、tool_use）：不得重送。
    Started,
}

/// 單次請求的失敗。
pub(crate) struct AttemptError {
    pub error: anyhow::Error,
    pub output: Output,
    /// 斷線前已累積、可保留以繼續回合的內容（FR-168-28）。None 時不保留。
    pub preserved: Option<Generation>,
}

impl From<anyhow::Error> for AttemptError {
    fn from(error: anyhow::Error) -> Self {
        Self { error, output: Output::None, preserved: None }
    }
}

/// 一次可重送的模型請求；兩條路徑各實作一次，由 [`Retrier::run`] 反覆呼叫。
#[async_trait]
pub(crate) trait Attempt: Send {
    type Response: Send;
    async fn send(&mut self) -> Result<Self::Response, AttemptError>;
    /// 確定要重試時、送出重試提示之前呼叫。預設不做事；串流路徑可在此經 sink 送出內部事件（D-109）。
    fn on_retry(&mut self) {}
}

/// 重試後放棄時附加在原錯誤外層的說明；原錯誤型別仍可 `downcast_ref`。
#[derive(Debug)]
pub(crate) struct GaveUp {
    original: String,
    retries: u32,
    /// 因 `Retry-After` 過長而停止時的秒數。
    retry_after: Option<u64>,
    /// FR-168-28：斷線前已累積、可保留以繼續回合的內容。
    pub(crate) preserved: Option<Generation>,
}

impl std::fmt::Display for GaveUp {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.original)?;
        if let Some(secs) = self.retry_after {
            write!(f, " (server asked to retry after {secs}s)")?;
        }
        if self.retries > 0 {
            let noun = if self.retries == 1 { "retry" } else { "retries" };
            write!(f, " (gave up after {} {noun})", self.retries)?;
        }
        Ok(())
    }
}

/// 不含重試說明的原錯誤訊息；供依文字分類的呼叫端使用，避免說明中的數字影響分類（REQ-091）。
pub fn original_message(err: &anyhow::Error) -> String {
    match err.downcast_ref::<GaveUp>() {
        Some(g) => g.original.clone(),
        None => err.to_string(),
    }
}

/// 一個模型 client 的重試設定。
#[derive(Clone)]
pub(crate) struct Retrier {
    pub policy: RetryPolicy,
    pub timer: Arc<dyn RetryTimer>,
    /// fallback 鏈還有下一個模型（由呼叫端告知，FR-168-24）。
    pub fallback_next: bool,
}

impl Retrier {
    pub fn from_env() -> Self {
        Self {
            policy: RetryPolicy::from_env(),
            timer: Arc::new(SystemTimer),
            fallback_next: false,
        }
    }

    /// 執行 `attempt`，依規則等待後重試，直到成功或放棄。
    ///
    /// 等待就在本 future 內：呼叫端丟棄 future（中斷）後不會再送出請求。
    pub async fn run<A: Attempt>(&self, mut attempt: A) -> Result<A::Response, anyhow::Error> {
        let mut budget = Budget::new(self.policy.max_retries, self.fallback_next);
        let mut last_notice: Option<RetryNotice> = None;
        loop {
            let sent_at = Instant::now();
            let AttemptError { error, output, preserved } = match attempt.send().await {
                Ok(value) => {
                    if let Some(notice) = last_notice.take() {
                        notice::send_recovery(&notice);
                    }
                    return Ok(value);
                }
                Err(failed) => failed,
            };
            let waited = sent_at.elapsed();
            let Some(kind) = classify(&error) else {
                return Err(give_up(error, budget.used(), None, preserved));
            };
            let retry_after = retry_after_secs(&error);
            if let Some(secs) = retry_after.filter(|&s| s > RETRY_AFTER_LIMIT_SECS) {
                return Err(give_up(error, budget.used(), Some(secs), preserved));
            }
            let Some(step) = budget.take(kind, output) else {
                return Err(give_up(error, budget.used(), None, preserved));
            };
            if kind == FailureKind::Connection {
                // SA-376（FR-327-06）：可能是用戶端憑證已輪替。
                crate::tls::reload_client_identity();
            }
            attempt.on_retry();
            let (error_category, error_status) = category(kind, &error);
            let is_overloaded = error_status == Some(529);
            let delay = self.policy.delay(step.attempt, retry_after, self.timer.jitter(), is_overloaded);
            let notice = RetryNotice {
                reason: reason(kind, &error),
                delay,
                attempt: step.attempt,
                max_attempts: step.max_attempts,
                error: error_category,
                error_status,
                no_response: header_timeout(&error).map(|retry_wait| NoResponse { waited, retry_wait }),
            };
            last_notice = Some(notice.clone());
            notice::send(&notice);
            self.timer.sleep(delay).await;
        }
    }
}

fn give_up(error: anyhow::Error, retries: u32, retry_after: Option<u64>, preserved: Option<Generation>) -> anyhow::Error {
    if retries == 0 && retry_after.is_none() && preserved.is_none() {
        return error;
    }
    let original = error.to_string();
    error.context(GaveUp { original, retries, retry_after, preserved })
}
