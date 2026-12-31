//! Chat Completions 協定的設定（REQ-323 第 1b 批，段一）。
//!
//! `ChatConfig` 由段二的單一取得點組裝；段一只負責欄位定義。版本由呼叫端
//! 傳入，不使用本 crate 的 `CARGO_PKG_VERSION`（設計規則 1）。不含任何金鑰值。

use super::headers::ExtraHeaders;
use super::protocol::Protocol;

/// 輸出上限欄位名稱（OpenAI 相容：`max_tokens` 或 `max_completion_tokens`）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum MaxTokensField {
    #[default]
    MaxTokens,
    MaxCompletionTokens,
}

impl MaxTokensField {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::MaxTokens => "max_tokens",
            Self::MaxCompletionTokens => "max_completion_tokens",
        }
    }
}

/// Chat Completions 協定的請求設定；不含任何金鑰值。
///
/// `Debug` 只列欄位名稱，標頭只列名稱不列值（NFR-323-01）。
#[derive(Clone, Default)]
pub struct ChatConfig {
    /// 供應商 id（與 settings 中的 `providers.<id>` 相同）。
    pub provider_id: String,
    /// 基本網址（已去掉結尾的 `/`），請求送到 `{base_url}/chat/completions` 與 `{base_url}/models`。
    pub base_url: String,
    /// 傳給供應商的模型名稱（`provider/model` 的後段）。
    pub model: String,
    /// `ommd --version` 的值，由呼叫端傳入（不使用本 crate 的 `CARGO_PKG_VERSION`）。
    pub version: String,
    /// 額外標頭（只送給該供應商）。
    pub headers: ExtraHeaders,
    /// 輸出上限欄位名稱，預設 `max_tokens`。
    pub max_tokens_field: MaxTokensField,
    /// 使用者明確設定的輸出上限；`None` 時不送上限欄位。
    pub limit_output: Option<u32>,
    /// 模型清單回報的 context window；`None` 時不送。
    pub limit_context: Option<u32>,
    /// 推理等級；在 `effort_levels` 內才送 `reasoning_effort`。
    pub effort: Option<String>,
    /// 端點接受的等級清單。
    pub effort_levels: Vec<String>,
    /// 401 錯誤訊息用的金鑰來源（不是金鑰值）。
    pub key_source: Option<String>,
    /// 供應商使用的協定，決定請求路徑、本體與串流解碼。
    pub protocol: Protocol,
    /// 是否請求供應商回傳推理摘要（Responses `reasoning.summary: "auto"`）。
    pub reasoning_summary: bool,
}

impl std::fmt::Debug for ChatConfig {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ChatConfig")
            .field("provider_id", &self.provider_id)
            .field("base_url", &crate::error::endpoint_host(&self.base_url))
            .field("model", &self.model)
            .field("version", &self.version)
            .field("headers", &self.headers)
            .field("max_tokens_field", &self.max_tokens_field)
            .field("limit_output", &self.limit_output)
            .field("limit_context", &self.limit_context)
            .field("effort", &self.effort)
            .field("effort_levels", &self.effort_levels)
            .field("key_source", &self.key_source)
            .field("protocol", &self.protocol)
            .field("reasoning_summary", &self.reasoning_summary)
            .finish()
    }
}

#[cfg(test)]
mod tests;
