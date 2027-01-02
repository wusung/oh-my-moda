//! 模型 API 錯誤在互動畫面上的文字（REQ-315 FR-315-11；D-216）。
//!
//! 有狀態碼時為 `API Error: <狀態碼> <訊息>`，串流中的錯誤事件沒有狀態碼，為 `API Error: <訊息>`
//!（同 Claude Code 2.1.357）。訊息來自端點，屬不可信內容：移除控制字元、併成一行並遮蔽憑證。
//! `-p` 與輸出不是終端時不使用，仍為錯誤的 `Display`。

pub(crate) mod category;
pub(crate) mod redact;
mod result_kind;

use crate::loop_::FallbackExhausted;
use crate::terminal_text::strip_terminal_controls;
use oh_my_moda_config::debug;
use oh_my_moda_model::anthropic::sse_error::StreamApiError;
use oh_my_moda_model::error::{ErrorDetail, HttpStatusError};
use serde_json::Value;
use std::io::IsTerminal;

pub(crate) use redact::{redact, remember};
pub use result_kind::is_api_error;

/// 沒有 `error.message` 時顯示的本文字元數。
const BODY_CHARS: usize = 200;
/// 訊息的顯示上限，避免端點洗版。
const MESSAGE_CHARS: usize = 2000;
/// 除錯紀錄的上限。
const LOG_CHARS: usize = 4000;

/// 顯示文字（單行、沒有樣式）；不是模型 API 的錯誤（連線失敗、設定錯誤等）回傳 `None`。
pub fn text(err: &anyhow::Error) -> Option<String> {
    let shown = if let Some(e) = err.downcast_ref::<FallbackExhausted>() {
        return text(e.last.as_ref()?);
    } else if let Some(e) = err.downcast_ref::<HttpStatusError>() {
        let detail = match &e.detail {
            ErrorDetail::Message(message) => ellipsize(clean(message), MESSAGE_CHARS),
            ErrorDetail::Body(body) => head(&clean(body), BODY_CHARS).to_string(),
        };
        match detail.as_str() {
            "" => format!("{} status code (no body)", e.status),
            detail => format!("{} {detail}", e.status),
        }
    } else if let Some(e) = err.downcast_ref::<StreamApiError>() {
        match clean(&e.message) {
            message if message.is_empty() => clean(&e.error_type),
            // 事件沒有 `error.message` 時，`message` 是整個事件的 JSON。
            message if is_event(&e.message) => head(&message, BODY_CHARS).to_string(),
            message => ellipsize(message, MESSAGE_CHARS),
        }
    } else {
        return None;
    };
    Some(format!("API Error: {shown}"))
}

/// 放進其他訊息中的錯誤：stdout 是終端時同 [`text`]，否則為原文。
pub(crate) fn for_stdout(err: &anyhow::Error) -> String {
    let shown = if std::io::stdout().is_terminal() { text(err) } else { None };
    shown.unwrap_or_else(|| err.to_string())
}

/// 把較完整的內容寫入除錯紀錄（類別 `api`），同樣遮蔽。
pub fn log(err: &anyhow::Error) {
    debug::log_with("api", || {
        let (err, tried) = match err.downcast_ref::<FallbackExhausted>() {
            Some(e) => (e.last.as_ref().unwrap_or(err), format!(" (models tried: {})", clean(&e.tried.join(", ")))),
            None => (err, String::new()),
        };
        let detail = match (err.downcast_ref::<HttpStatusError>(), err.downcast_ref::<StreamApiError>()) {
            (Some(e), _) => {
                let (ErrorDetail::Message(body) | ErrorDetail::Body(body)) = &e.detail;
                format!("HTTP {} from {}: {}", e.status, clean(&e.host), ellipsize(clean(body), LOG_CHARS))
            }
            (None, Some(e)) => format!("stream error {}: {}", clean(&e.error_type), ellipsize(clean(&e.message), LOG_CHARS)),
            (None, None) => "unknown API error".to_string(),
        };
        format!("{detail}{tried}")
    });
}

/// 移除控制字元、把換行與連續空白併成一格（不得偽裝成其他列），再遮蔽憑證。
fn clean(text: &str) -> String {
    let text = strip_terminal_controls(text);
    redact::redact(&text.split_whitespace().collect::<Vec<_>>().join(" "))
}

fn is_event(message: &str) -> bool {
    serde_json::from_str::<Value>(message).is_ok_and(|v| v["type"] == "error")
}

fn head(text: &str, max: usize) -> &str {
    text.char_indices().nth(max).map_or(text, |(end, _)| &text[..end])
}

fn ellipsize(text: String, max: usize) -> String {
    match head(&text, max) {
        cut if cut.len() < text.len() => format!("{cut}…"),
        _ => text,
    }
}

#[cfg(test)]
mod tests;
