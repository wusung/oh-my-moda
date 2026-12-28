//! 上下文超限錯誤的樣式判斷（REQ-310 FR-310-08）。
//!
//! 比對不分大小寫。`RetryHints::parse` 在截斷前以完整本文計算 `context_overflow`，
//! 因此關鍵字即使落在 200 字摘要之後也能判出（AC-310-06 (b)）。

use crate::error::HttpStatusError;

/// Anthropic／OpenAI 相容格式的超限樣式。
const OVERFLOW_PATTERNS: &[&str] = &["prompt is too long", "context_length_exceeded", "contextwindowexceedederror"];
/// LiteLLM／moda 經 NIM 回傳的樣式：兩個關鍵字同時出現。
const NIM_EXCEPTION: &str = "nvidia_nimexception";
const MAX_CONTEXT: &str = "maximum context";

/// 文字是否含上下文超限樣式（不分大小寫）。
pub fn is_overflow_text(text: &str) -> bool {
    let lower = text.to_lowercase();
    OVERFLOW_PATTERNS.iter().any(|p| lower.contains(p))
        || (lower.contains(NIM_EXCEPTION) && lower.contains(MAX_CONTEXT))
}

/// 模型呼叫的錯誤是否為上下文超限。HTTP 錯誤優先看完整本文判斷的旗標，再看摘要與訊息文字。
pub fn is_overflow(err: &anyhow::Error) -> bool {
    if let Some(e) = err.downcast_ref::<HttpStatusError>() {
        let detail = match &e.detail {
            crate::error::ErrorDetail::Message(text) | crate::error::ErrorDetail::Body(text) => text.as_str(),
        };
        return e.hints.context_overflow
            || is_overflow_text(&e.snippet)
            || is_overflow_text(detail)
            || is_overflow_text(&e.to_string());
    }
    is_overflow_text(&format!("{err:#}"))
}

#[cfg(test)]
mod tests;
