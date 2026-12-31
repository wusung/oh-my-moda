//! 子代理因 API 錯誤中止時的回報（REQ-403）。

use crate::agent::Agent;
use crate::api_error::{self, category};
use crate::loop_::FallbackExhausted;
use oh_my_moda_model::anthropic::sse_error::StreamApiError;
use oh_my_moda_model::error::{ErrorDetail, HttpStatusError};
use serde_json::Value;

/// 中止原因；文字在 [`ApiFailure::message`] 才組成。
pub(super) struct ApiFailure {
    pub(super) category: category::Category,
    /// 可讀的錯誤文字（已移除控制字元、遮蔽憑證）。
    text: String,
    /// 實際送給 API 的模型。
    model: String,
}

impl ApiFailure {
    /// 不是 API 錯誤時把原錯誤交回。
    pub(super) fn inspect(err: anyhow::Error, agent: &Agent) -> Result<Self, anyhow::Error> {
        let Some(category) = category::of(&err) else { return Err(err) };
        Ok(Self { category, text: readable(category::cause(&err), category.status), model: sent_model(&err, agent) })
    }

    pub(super) fn message(&self) -> String {
        let status = self.category.status.map(|s| format!(", HTTP {s}")).unwrap_or_default();
        format!(
            "Agent terminated early due to an API error: {} (error type {}{status}, model sent to the API: {})",
            self.text, self.category.kind, self.model
        )
    }
}

fn is_json(text: &str) -> bool {
    serde_json::from_str::<Value>(text).is_ok_and(|v| v.is_object() || v.is_array())
}

/// 端點沒有給 `error.message` 時，不貼原始回應 JSON。
fn readable(err: &anyhow::Error, status: Option<u16>) -> String {
    let raw_json = err
        .downcast_ref::<HttpStatusError>()
        .is_some_and(|e| matches!(&e.detail, ErrorDetail::Body(body) if is_json(body)))
        || err.downcast_ref::<StreamApiError>().is_some_and(|e| is_json(&e.message));
    let shown = if raw_json { None } else { api_error::text(err) };
    let fallback = || match status {
        Some(status) => format!("API Error: {status} status code"),
        None => "API Error: stream error".to_string(),
    };
    shown.unwrap_or_else(fallback)
}

fn sent_model(err: &anyhow::Error, agent: &Agent) -> String {
    let tried = err.downcast_ref::<FallbackExhausted>().and_then(|e| e.tried.last().cloned());
    let Some(name) = tried.or_else(|| agent.model.model_name()) else { return "unknown".to_string() };
    agent.settings.model_overrides.get(&name).cloned().unwrap_or(name)
}
