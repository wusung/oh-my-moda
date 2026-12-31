//! REQ-323 FR-323-01：供應商定義的欄位與欄位驗證。
//!
//! `ProviderSettings` 對應 settings 的 `providers.<id>` 區段（REQ-221 既有鍵，
//! 並補充第 1 期新增的 `api`、`compatibility`、`capabilities`、`headers`、`models`）；
//! `ProvidersSettings` 是頂層 `providers`：id → 設定。`moda` 為預設供應商。

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fmt;
use super::super::redacted;

/// 預設供應商 id（與 `credentials::DEFAULT_PROVIDER` 相同）。
pub const DEFAULT_PROVIDER: &str = "moda";

/// 供應商 id 長度上限（FR-323-02）。
pub const MAX_PROVIDER_ID_LEN: usize = 64;

/// 第 2 期保留給訂閱型供應商，使用者自行定義時視為無效（FR-323-02、FR-323-06）。
pub const RESERVED_PROVIDER_IDS: &[&str] = &["chatgpt", "github-copilot"];

/// 認得的 `api` 協定值；`api` 未設時，由主機決定：`api.openai.com` 用 `responses`，其他用 `chat-completions`（FR-323-32）。
pub const API_CHAT_COMPLETIONS: &str = "chat-completions";
pub const API_RESPONSES: &str = "responses";

/// 驗證供應商 id 格式（FR-323-02）：小寫英數、`-`、`_`、`.`，以英數開頭，
/// 最長 64 字元；保留 id 不得由使用者定義。
pub fn is_valid_provider_id(id: &str) -> bool {
    let mut chars = id.chars();
    let Some(first) = chars.next() else { return false };
    // 首字元必須是小寫英數（a-z、0-9），不允許大寫與符號開頭（如 `.acme`、`Acme` 停用）。
    if !first.is_ascii_lowercase() && !first.is_ascii_digit() {
        return false;
    }
    if RESERVED_PROVIDER_IDS.contains(&id) {
        return false;
    }
    id.len() <= MAX_PROVIDER_ID_LEN
        && id.chars()
            .skip(1)
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-' || c == '_' || c == '.')
}

/// `providers.<id>` 的完整欄位（FR-323-01）。
#[derive(Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProviderSettings {
    #[serde(default, rename = "apiKey", skip_serializing_if = "String::is_empty")]
    pub api_key: String,
    /// 自訂供應商端點（含版本路徑），請求送到 `{baseURL}/chat/completions`，不自動補 `/v1`。
    #[serde(default, rename = "baseURL", skip_serializing_if = "String::is_empty")]
    pub base_url: String,
    /// 顯示名稱，預設為 id。
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub name: String,
    /// 金鑰的環境變數名稱，依序取第一個非空值。
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub env: Vec<String>,
    /// 協定：第 1 期僅認得 `chat-completions`，未設時預設為 chat-completions。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub api: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub compatibility: Option<Compatibility>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub capabilities: Option<Capabilities>,
    /// 額外標頭（第 1b 批實際送出；本單只解析與檢查，值視為機密，Debug 不印出值）。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub headers: Option<BTreeMap<String, String>>,
    /// 模型補充資料（不是允許清單；限制模型使用 availableModels，鍵為送給供應商的模型名稱）。
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub models: BTreeMap<String, ProviderModel>,
}

/// 端點與最大輸出欄位名稱（`max_tokens` 或 `max_completion_tokens`）。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum MaxTokensField {
    #[serde(rename = "max_tokens")]
    MaxTokens,
    #[serde(rename = "max_completion_tokens")]
    MaxCompletionTokens,
}

/// `compatibility` 欄位。
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Compatibility {
    #[serde(default, rename = "maxTokensField", skip_serializing_if = "Option::is_none")]
    pub max_tokens_field: Option<MaxTokensField>,
}

/// 輸入類型（`capabilities.input`，預設只有文字）。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum InputType {
    #[serde(rename = "text")]
    Text,
    #[serde(rename = "image")]
    Image,
}

/// 推理能力（`capabilities.reasoning`）。
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReasoningCapability {
    pub supported: bool,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub effort: Vec<String>,
}

/// `capabilities` 欄位。
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Capabilities {
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub input: Vec<InputType>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reasoning: Option<ReasoningCapability>,
}

/// `models.<model>` 的單一條目。
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProviderModel {
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit: Option<ModelLimit>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub compatibility: Option<Compatibility>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub capabilities: Option<Capabilities>,
}

/// `limit.context` 與 `limit.output`。
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ModelLimit {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub context: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub output: Option<u32>,
}

/// `ProvidersSettings` 是頂層 `providers`：provider id → 設定。
pub type ProvidersSettings = BTreeMap<String, ProviderSettings>;

impl fmt::Debug for ProviderSettings {
    // api_key 與 headers 值為機密（NFR-323-01）：Debug 不印出金鑰值與標頭值，
    // 只印出標頭名稱；env 是變數名稱，非金鑰值，可以印。
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ProviderSettings")
            .field("api_key", &"<secret>")
            .field("base_url", &redacted::url(&self.base_url))
            .field("name", &self.name)
            .field("env", &self.env)
            .field("api", &self.api)
            .field("compatibility", &self.compatibility)
            .field("capabilities", &self.capabilities)
            .field(
                "headers",
                &self
                    .headers
                    .as_ref()
                    .map(|m| m.keys().cloned().collect::<Vec<String>>()),
            )
            .field("models", &self.models)
            .finish()
    }
}

#[cfg(test)]
mod tests;
