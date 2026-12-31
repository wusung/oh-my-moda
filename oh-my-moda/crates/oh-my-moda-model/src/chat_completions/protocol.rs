//! 供應商協定介面：Chat Completions 與 Responses 共用的請求與串流解碼（REQ-323 第 2 批，段一）。
//!
//! 純介面，不含金鑰、標頭或網路邏輯。`ChatCompletions` 為唯一現有實作；
//! `Responses` 在第 2 個 commit 加入。兩種協定只有路徑、請求本體、串流解碼
//! 三處不同，重試、逾時、金鑰、標頭與錯誤處理共用 client.rs。

use serde_json::Value;

use super::config::ChatConfig;
use super::events::ChatStream;

/// 供應商使用的協定；每種協定一行。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Protocol {
    #[default]
    ChatCompletions,
    /// OpenAI Responses API（`POST {base_url}/responses`）。
    Responses,
}

/// 把供應商的串流轉成 Anthropic 格式事件。
pub(crate) trait Decoder: Send {
    /// 餵入一個已解析的串流片段，回傳要送 sink 的 Anthropic 格式事件。
    fn feed(&mut self, event: &Value) -> Vec<Value>;
    /// 串流結束時呼叫一次，回傳結尾事件。
    fn finish(&mut self) -> Vec<Value>;
    /// 已收到 `finish_reason`（之後才斷線不算失敗）。
    fn is_complete(&self) -> bool;
    /// 停止原因是輸出上限：請求沒帶上限時不可重試。
    fn hit_length_limit(&self) -> bool;
    /// 收到 `response.completed` 後的供應商輸出項目；預設回空。
    fn items(&mut self) -> Vec<Value> {
        let _ = self;
        Vec::new()
    }
}

impl Protocol {
    /// 請求路徑，例如 `"chat/completions"`。
    pub(crate) fn path(self) -> &'static str {
        match self {
            Self::ChatCompletions => "chat/completions",
            Self::Responses => "responses",
        }
    }

    /// 建立請求本體（`POST {base_url}/{path}`）。
    pub(crate) fn build_request(self, config: &ChatConfig, prompt: &str, tools: Option<&[Value]>) -> Value {
        match self {
            Self::ChatCompletions => super::request::build_request(config, prompt, tools),
            Self::Responses => super::responses::request::build_request(config, prompt, tools),
        }
    }

    /// 輸出上限欄位名稱，例如 `"max_tokens"`。
    pub(crate) fn max_tokens_key(self, config: &ChatConfig) -> &'static str {
        match self {
            Self::ChatCompletions => config.max_tokens_field.as_str(),
            Self::Responses => "max_output_tokens",
        }
    }

    /// 建立該協定的串流解碼器。`origin` 為 `<供應商 id>/<模型>`，Responses 協定用於
    /// 建立 `provider_items`；Chat Completions 不使用。
    pub(crate) fn decoder(self, origin: &str) -> Box<dyn Decoder> {
        match self {
            Self::ChatCompletions => Box::new(ChatStream::default()),
            Self::Responses => {
                Box::new(super::responses::events::ResponsesStream::default().with_origin(origin.to_string()))
            }
        }
    }
}
