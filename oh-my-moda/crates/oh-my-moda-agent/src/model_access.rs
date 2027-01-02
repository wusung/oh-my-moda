//! 由 `Settings` 建立模型用戶端的唯一入口（D-113／REQ-292 FR-292-03）。
//!
//! endpoint 與金鑰都由 `Settings::model_access` 系列一起取得；金鑰在每次請求時重新解析
//!（登入／登出同一 session 立即生效，REQ-221），因此每次請求也都重新檢查。
//! 被拒絕時請求回錯誤，不會改用其他金鑰，也不會送出不帶金鑰的請求。
//! endpoint 只在建立時解析一次，解析器針對同一個 endpoint 決定金鑰（D-242）。
//!
//! 供應商接線（REQ-323）：見 `model_access/route.rs`（`route`/`model_for`/`switch`）與
//! `model_access/unsupported.rs`（`UnsupportedModel`）。現有 `anthropic`／`moda` 函式保留，
//! 呼叫處逐一改經 `model_for` 建立，選用自訂供應商時不得仍送到 moda。

use oh_my_moda_config::settings::{Endpoint, Settings};
use oh_my_moda_model::anthropic::{AnthropicModel, KeyResolver};
use oh_my_moda_model::moda::ModaModel;
use oh_my_moda_model::model_gate::ModelGate;
use oh_my_moda_model::model_overrides::ModelOverrides;
use oh_my_moda_model::traits::Model;
use std::sync::Arc;

pub mod catalog;
pub mod custom;
pub mod route;
pub mod unsupported;
pub use catalog::{check, models};
pub use custom::{header_validation_warnings, key_label};
pub use route::{destination_notice, model_for, route, switch, Route};
pub use unsupported::UnsupportedModel;

fn resolver(settings: &Settings, endpoint: Endpoint, with_setup_token: bool) -> KeyResolver {
    let settings = settings.clone();
    Arc::new(move || {
        let key = settings.access_at(&endpoint, with_setup_token)?.api_key;
        crate::api_error::remember(key.as_deref()); // 端點送回金鑰時遮蔽（REQ-315 FR-315-11）
        Ok(key)
    })
}

/// `modelOverrides` 的對應；每次送出改用其他 ID 的請求都寫入 debug log（FR-177-09）。
fn overrides(settings: &Settings) -> ModelOverrides {
    ModelOverrides::new(settings.model_overrides.clone(), |logical, wire| {
        oh_my_moda_config::debug::log_with("api", || format!("model={wire} (logical={logical})"));
    })
}

/// `deniedModels` 與 `availableModels` 的送出前判斷（D-411 + D-415）。
/// D-411 查封鎖；D-415 補上允許清單。未設 `availableModels` 時不限制。
fn gate(settings: &Settings) -> ModelGate {
    let policy = settings.model_policy.clone();
    let mut gate = ModelGate::new(move |name| {
        let denied = policy.is_denied(name);
        if denied {
            oh_my_moda_config::debug::log_with("api", || format!("request not sent: model={name} is in deniedModels"));
        }
        denied
    });
    // D-415：補上允許清單把關（availableModels）。邏輯模型名不在清單內時攔截請求。
    let settings = settings.clone();
    gate = gate.with_allowed(move |name| {
        let allowed = settings.model_allowed(name);
        if !allowed {
            oh_my_moda_config::debug::log_with("api", || format!("request not sent: model={name} is not in availableModels"));
        }
        allowed
    });
    gate
}

/// Anthropic Messages 協定。
pub fn anthropic(settings: &Settings, model: String) -> AnthropicModel {
    anthropic_with(settings, model, false)
}

/// 同 [`anthropic`]，沒有其他金鑰時使用 `setup-token` 儲存的長效憑證。
pub fn anthropic_or_setup_token(settings: &Settings, model: String) -> AnthropicModel {
    anthropic_with(settings, model, true)
}

fn anthropic_with(settings: &Settings, model: String, with_setup_token: bool) -> AnthropicModel {
    let endpoint = settings.endpoint();
    AnthropicModel::new(endpoint.url.clone(), None, model)
        .with_model_overrides(overrides(settings))
        .with_model_gate(gate(settings))
        .with_key_resolver(resolver(settings, endpoint, with_setup_token))
        .with_portable_tool_ids(settings.has_custom_provider())
}

/// OpenAI 相容協定（`/chat/completions`），使用指定的模型名稱（供 `model_for` 使用）。
pub fn moda_with_model(settings: &Settings, model: Option<String>) -> ModaModel {
    let endpoint = settings.endpoint();
    ModaModel::new(endpoint.url.clone(), None)
        .with_model_overrides(overrides(settings))
        .with_model_gate(gate(settings))
        .with_key_resolver(resolver(settings, endpoint, false))
        .with_default_model(model)
}

/// OpenAI 相容協定（`/chat/completions`），使用設定的主模型。
pub fn moda(settings: &Settings) -> ModaModel {
    moda_with_model(settings, settings.resolved_model())
}

/// 設定的主模型，走 `/chat/completions`。沒有設定模型時照舊由 `ModaModel` 決定。
pub fn moda_session(settings: &Settings) -> Arc<dyn Model> {
    match settings.resolved_model() {
        Some(name) => model_for(settings, &name, |name| Arc::new(moda_with_model(settings, Some(name)))),
        None => Arc::new(moda(settings)),
    }
}

#[cfg(test)]
mod tests;
