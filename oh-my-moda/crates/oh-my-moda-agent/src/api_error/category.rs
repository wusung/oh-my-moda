//! 模型 API 錯誤的類型、HTTP 狀態、能否回部分輸出（REQ-403；類型沿用 REQ-309 FR-309-23）。

use crate::loop_::FallbackExhausted;
use oh_my_moda_model::anthropic::sse_error::StreamApiError;
use oh_my_moda_model::error::{http_status_of, HttpStatusError};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Category {
    pub(crate) kind: &'static str,
    /// 串流中的錯誤事件沒有對應狀態時為 `None`。
    pub(crate) status: Option<u16>,
    /// 限流、過載、伺服器錯誤：已產生的文字可以交回。
    pub(crate) partial_ok: bool,
}

/// 備援鏈全部失敗時取最後一個模型的錯誤。
pub(crate) fn cause(err: &anyhow::Error) -> &anyhow::Error {
    err.downcast_ref::<FallbackExhausted>().and_then(|e| e.last.as_ref()).unwrap_or(err)
}

/// 不是端點回應的 API 錯誤（連線失敗、預算、回合上限等）回 `None`。
pub(crate) fn of(err: &anyhow::Error) -> Option<Category> {
    let err = cause(err);
    if let Some(stream) = err.downcast_ref::<StreamApiError>() {
        let (kind, partial_ok) = match stream.error_type.as_str() {
            "overloaded_error" | "api_error" => ("server_error", true),
            "rate_limit_error" => ("rate_limit", true),
            _ => ("unknown", false),
        };
        return Some(Category { kind, status: stream.http_status(), partial_ok });
    }
    let status = http_status_of(err)?;
    let not_found = err
        .downcast_ref::<HttpStatusError>()
        .is_some_and(|e| e.hints.error_type.as_deref() == Some("not_found_error"));
    let (kind, partial_ok) = match status {
        429 => ("rate_limit", true),
        500..=599 => ("server_error", true),
        401 => ("authentication_failed", false),
        404 if not_found => ("model_not_found", false),
        _ => ("unknown", false),
    };
    Some(Category { kind, status: Some(status), partial_ok })
}

#[cfg(test)]
mod tests;
