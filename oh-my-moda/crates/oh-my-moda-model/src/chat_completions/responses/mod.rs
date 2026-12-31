//! OpenAI Responses API 協定（REQ-323 第 2 批）。
//!
//! 純請求本體與串流解碼，不含金鑰、標頭或網路邏輯。與 Chat Completions 共用
//! `tool_call_id::sanitize_id`、`request::tool_arguments` 與 `events::classify_error`。

pub mod events;
pub mod request;
