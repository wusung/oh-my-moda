//! 錯誤分類：是否可重試、屬於哪一類（FR-168-17、19、20）。
//!
//! 只看型別與結構化欄位，不比對訊息文字。

use crate::anthropic::sse_error::StreamApiError;
use crate::error::{HttpStatusError, TransportError, TransportKind};

/// 可重試錯誤的類別（決定適用的次數上限）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum FailureKind {
    /// 暫時性 429。
    RateLimit,
    /// 408。
    RequestTimeout,
    /// 5xx、串流中的 `overloaded_error`／`api_error`。
    Server,
    /// 連不上、連線中斷、回應未完整。
    Connection,
    /// 閒置讀取逾時。
    ReadTimeout,
}

/// 可重試時回類別；`None`＝不重試。
pub(super) fn classify(err: &anyhow::Error) -> Option<FailureKind> {
    if let Some(e) = err.downcast_ref::<HttpStatusError>() {
        return classify_http(e);
    }
    if let Some(e) = err.downcast_ref::<StreamApiError>() {
        return e.http_status().map(|_| FailureKind::Server);
    }
    match err.downcast_ref::<TransportError>()?.kind {
        TransportKind::Connection => Some(FailureKind::Connection),
        TransportKind::ReadTimeout => Some(FailureKind::ReadTimeout),
        TransportKind::Certificate | TransportKind::Other => None,
    }
}

fn classify_http(e: &HttpStatusError) -> Option<FailureKind> {
    if e.hints.should_retry == Some(false) {
        return None;
    }
    match e.status {
        429 if e.hints.is_quota_exhausted() => None,
        429 => Some(FailureKind::RateLimit),
        408 => Some(FailureKind::RequestTimeout),
        500..=599 => Some(FailureKind::Server),
        _ => None,
    }
}

/// 回應要求的 `Retry-After` 秒數。
pub(super) fn retry_after_secs(err: &anyhow::Error) -> Option<u64> {
    err.downcast_ref::<HttpStatusError>()?.hints.retry_after_secs
}

/// `system/api_retry` 事件的 `error` 與 `error_status`（FR-168-29 對應表）。
pub(super) fn category(kind: FailureKind, err: &anyhow::Error) -> (&'static str, Option<u16>) {
    let status = match err.downcast_ref::<HttpStatusError>() {
        Some(e) => Some(e.status),
        None => err.downcast_ref::<StreamApiError>().and_then(StreamApiError::http_status),
    };
    let error = match kind {
        FailureKind::RateLimit => "rate_limit",
        FailureKind::Server if status == Some(529) => "overloaded",
        FailureKind::Server => "server_error",
        FailureKind::RequestTimeout | FailureKind::Connection | FailureKind::ReadTimeout => "unknown",
    };
    (error, status)
}

/// 未收到回應標頭就讀取逾時時，讀取逾時的設定值。
pub(super) fn header_timeout(err: &anyhow::Error) -> Option<std::time::Duration> {
    err.downcast_ref::<TransportError>()?.header_timeout
}

/// 提示中顯示的原因；不含端點回應本文。
pub(super) fn reason(kind: FailureKind, err: &anyhow::Error) -> String {
    if let Some(e) = err.downcast_ref::<HttpStatusError>() {
        return format!("HTTP {}", e.status);
    }
    match kind {
        FailureKind::Server => match err.downcast_ref::<StreamApiError>() {
            Some(e) if e.is_overloaded() => "API overloaded".to_string(),
            _ => "API server error".to_string(),
        },
        FailureKind::ReadTimeout => "read timeout".to_string(),
        _ => "connection error".to_string(),
    }
}

#[cfg(test)]
mod tests;
