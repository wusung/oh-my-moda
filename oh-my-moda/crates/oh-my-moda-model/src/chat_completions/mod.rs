//! Chat Completions 協定（REQ-323 第 1b 批，段一）。
//!
//! 對 OpenAI 相容端點的請求對應、錯誤、額外標頭與 User-Agent、模型清單。
//! 只有 `oh-my-moda-model` 的新檔；`moda.rs` 不改。

mod anthropic;
pub mod client;
pub mod config;
mod events;
pub mod headers;
pub mod models;
pub mod protocol;
pub mod request;
pub mod responses;

pub use client::ChatCompletionsModel;
pub use config::ChatConfig;
pub use headers::{ExtraHeaders, HeaderRejected};
pub use models::list_models;
pub use request::build_request;
