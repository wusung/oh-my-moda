//! D-048：Anthropic 串流中的 `{"type":"error"}` 事件與串流截斷。
//!
//! 對標 Claude Code：串流錯誤要回報給使用者（`API error (<type>): <message>`），
//! 不得被當成空回應吞掉。

use crate::error::{TransportError, TransportKind};
use serde_json::Value;

/// 串流中收到的 API 錯誤事件。
#[derive(Debug, Clone)]
pub struct StreamApiError {
    /// `error.type`，例 `overloaded_error`。
    pub error_type: String,
    /// `error.message`。
    pub message: String,
    /// 錯誤發生前是否已輸出文字或 tool_use（已輸出就不重試）。
    pub output_started: bool,
}

impl StreamApiError {
    /// 從 `{"type":"error","error":{"type":..,"message":..}}` 建立；非 error 事件回 `None`。
    pub fn from_event(event: &Value, output_started: bool) -> Option<Self> {
        if event.get("type").and_then(Value::as_str) != Some("error") {
            return None;
        }
        let field = |name: &str| {
            event
                .pointer(&format!("/error/{name}"))
                .and_then(Value::as_str)
                .map(str::to_string)
        };
        Some(Self {
            error_type: field("type").unwrap_or_else(|| "api_error".to_string()),
            message: field("message").unwrap_or_else(|| event.to_string()),
            output_started,
        })
    }

    /// 是否為 overloaded。
    pub fn is_overloaded(&self) -> bool {
        self.error_type == "overloaded_error"
    }

    /// 屬於伺服器錯誤（可重試）時對應的 HTTP 狀態碼；其他類型回 `None`。
    pub fn http_status(&self) -> Option<u16> {
        match self.error_type.as_str() {
            "overloaded_error" => Some(529),
            "api_error" => Some(500),
            _ => None,
        }
    }
}

impl std::fmt::Display for StreamApiError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "API error ({}): {}", self.error_type, self.message)
    }
}

impl std::error::Error for StreamApiError {}

/// 回應因 `stop_reason=max_tokens` 被截斷（對標 Claude Code「response exceeded the N
/// output token maximum」）：以錯誤結束回合，`-p` 非零結束碼，不把截斷內容當完整答案。
#[derive(Debug, Clone)]
pub struct MaxTokensError {
    /// 本次請求的 `max_tokens`。
    pub limit: u64,
}

impl std::fmt::Display for MaxTokensError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "response exceeded the {} output token maximum (stop_reason=max_tokens); \
             raise it with --max-tokens or OMMD_MAX_TOKENS",
            self.limit
        )
    }
}

impl std::error::Error for MaxTokensError {}

/// `stop_reason` 為 `max_tokens` 時回 Err。
pub(crate) fn check_stop_reason(stop_reason: Option<&str>, limit: u64) -> Result<(), anyhow::Error> {
    if stop_reason == Some("max_tokens") {
        return Err(anyhow::Error::new(MaxTokensError { limit }));
    }
    Ok(())
}

/// 串流在 `message_stop` 之前就結束（連線中斷、上游截斷）。
pub(crate) fn truncated_stream_error() -> anyhow::Error {
    anyhow::Error::new(TransportError {
        kind: TransportKind::Connection,
        message: "stream ended before message_stop".to_string(),
        header_timeout: None,
    })
}
