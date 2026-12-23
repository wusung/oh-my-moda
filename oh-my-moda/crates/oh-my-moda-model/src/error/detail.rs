//! 錯誤回應中給使用者看的文字（REQ-315 FR-315-11）。

use serde_json::Value;

/// 保留的字元數上限；顯示端另外截得更短，不會顯示到這裡的切口。
const KEEP_CHARS: usize = 8192;

/// 由完整本文取出，不受 [`super::HttpStatusError::snippet`] 截斷影響。內容未經過濾，不可直接輸出到終端。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ErrorDetail {
    /// 回應的 `error.message`。
    Message(String),
    /// 沒有 `error.message` 時的回應本文。
    Body(String),
}

impl Default for ErrorDetail {
    fn default() -> Self {
        Self::Body(String::new())
    }
}

impl ErrorDetail {
    pub(super) fn parse(body: &str) -> Self {
        let keep = |text: &str| text.chars().take(KEEP_CHARS).collect::<String>();
        let json: Value = serde_json::from_str(body).unwrap_or_default();
        match json.pointer("/error/message").and_then(Value::as_str).filter(|m| !m.trim().is_empty()) {
            Some(message) => Self::Message(keep(message)),
            None => Self::Body(keep(body)),
        }
    }
}

#[cfg(test)]
mod tests;
