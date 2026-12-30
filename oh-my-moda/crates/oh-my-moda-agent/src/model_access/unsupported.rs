//! `UnsupportedModel`：選用尚未支援的供應商（REQ-323 第 1a 批，FR-323-14）。
//!
//! `generate`／`stream` 都回錯誤，不發任何 HTTP 請求，因此也不會洩漏
//! 金鑰或標頭；`model_name` 回完整名稱；`with_model` 回 `None`。

use oh_my_moda_model::traits::{Generation, GenerationChunk, Model};
use async_trait::async_trait;
use futures::Stream;
use serde_json::Value;
use std::pin::Pin;
use std::sync::Arc;

/// 尚未支援的供應商模型。
#[derive(Debug)]
pub struct UnsupportedModel {
    /// 使用者給的完整模型名稱（例如 `acme/m1`）。
    pub name: String,
    /// 供應商 id（用於組織錯誤訊息）。
    pub provider: String,
    /// 顯示給使用者的錯誤訊息（英文）。
    pub reason: String,
}

impl UnsupportedModel {
    /// 尚未支援的供應商：`provider '<id>' is not supported yet (model '<name>')`。
    pub fn not_supported(provider: String, name: String) -> Self {
        let reason = format!("provider '{provider}' is not supported yet (model '{name}')");
        Self { name, provider, reason }
    }

    /// 由 `resolve_provider` 的原文錯誤建立（例如 `#` 錯誤）。
    pub fn new(name: String, reason: String) -> Self {
        Self { name, provider: "unknown".to_string(), reason }
    }

    /// 已停用的供應商：`provider '<id>' is disabled: <原因>`。
    pub fn disabled(provider: String, name: String, reason: String) -> Self {
        let msg = format!("provider '{provider}' is disabled: {reason}");
        Self { name, provider, reason: msg }
    }

    /// 由 `resolve_provider` 的原文錯誤建立（例如 `#` 錯誤）。
    pub fn from_resolve_error(name: String, reason: String) -> Self {
        Self { name, provider: "unknown".to_string(), reason }
    }
}

impl std::fmt::Display for UnsupportedModel {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.reason)
    }
}

#[async_trait]
impl Model for UnsupportedModel {
    async fn generate(
        &self,
        _prompt: &str,
        _tools: Option<Vec<Value>>,
    ) -> Result<Generation, anyhow::Error> {
        Err(anyhow::anyhow!("{}", self.reason))
    }

    async fn stream(
        &self,
        _prompt: &str,
        _tools: Option<Vec<Value>>,
    ) -> Result<
        Pin<Box<dyn Stream<Item = Result<GenerationChunk, anyhow::Error>> + Send>>,
        anyhow::Error,
    > {
        Err(anyhow::anyhow!("{}", self.reason))
    }

    fn with_model(&self, _model: &str) -> Option<Arc<dyn Model>> {
        None
    }

    fn model_name(&self) -> Option<String> {
        Some(self.name.clone())
    }
}
