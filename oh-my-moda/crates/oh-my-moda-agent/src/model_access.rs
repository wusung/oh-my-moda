//! 由 `Settings` 建立模型用戶端的唯一入口（D-113／REQ-292 FR-292-03）。
//!
//! endpoint 與金鑰都由 `Settings::model_access` 系列一起取得；金鑰在每次請求時重新解析
//!（登入／登出同一 session 立即生效，REQ-221），因此每次請求也都重新檢查。
//! 被拒絕時請求回錯誤，不會改用環境變數的金鑰，也不會送出不帶金鑰的請求。

use oh_my_moda_config::settings::{EndpointBlocked, ModelAccess, Settings};
use oh_my_moda_model::anthropic::{AnthropicModel, KeyResolver};
use oh_my_moda_model::moda::ModaModel;
use std::sync::Arc;

type Access = fn(&Settings) -> Result<ModelAccess, EndpointBlocked>;

fn resolver(settings: &Settings, access: Access) -> KeyResolver {
    let settings = settings.clone();
    Arc::new(move || {
        let key = access(&settings)?.api_key;
        crate::api_error::remember(key.as_deref()); // 端點送回金鑰時遮蔽（REQ-315 FR-315-11）
        Ok(key)
    })
}

/// Anthropic Messages 協定。
pub fn anthropic(settings: &Settings, model: String) -> AnthropicModel {
    AnthropicModel::new(settings.model_endpoint_or_default(), None, model)
        .with_key_resolver(resolver(settings, Settings::model_access))
}

/// 同 [`anthropic`]，沒有其他金鑰時使用 `setup-token` 儲存的長效憑證。
pub fn anthropic_or_setup_token(settings: &Settings, model: String) -> AnthropicModel {
    AnthropicModel::new(settings.model_endpoint_or_default(), None, model)
        .with_key_resolver(resolver(settings, Settings::model_access_or_setup_token))
}

/// OpenAI 相容協定（`/chat/completions`），使用設定的主模型。
pub fn moda(settings: &Settings) -> ModaModel {
    ModaModel::new(settings.model_endpoint_or_default(), None)
        .with_key_resolver(resolver(settings, Settings::model_access))
        .with_default_model(settings.resolved_model())
}

#[cfg(test)]
mod tests;
