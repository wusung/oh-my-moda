//! 由 `providers.<id>` 建立 Chat Completions 用戶端（REQ-323 FR-323-01、12～14、17）。
//!
//! 金鑰在每次請求時重新解析，只用該供應商自己的來源；沒有金鑰時的規則在 `Settings::provider_key`。

use oh_my_moda_config::credentials::KeySource;
use oh_my_moda_config::settings::{ProviderMaxTokensField, ProviderRef, ProviderSettings, Settings};
use oh_my_moda_model::anthropic::KeyResolver;
use oh_my_moda_model::chat_completions::config::MaxTokensField;
use oh_my_moda_model::chat_completions::{ChatCompletionsModel, ChatConfig, ExtraHeaders};
use std::sync::Arc;

/// 建立 `target` 的用戶端；設定不能使用時回原因（不含金鑰與標頭值）。
pub(super) fn build(settings: &Settings, target: &ProviderRef) -> Result<ChatCompletionsModel, String> {
    let id = &target.provider;
    let provider = settings.providers.get(id).ok_or_else(|| format!("provider '{id}' is not defined"))?;
    let config = config(settings, provider, target)?;
    Ok(ChatCompletionsModel::new(config, Some(resolver(settings, id.clone()))))
}

fn config(settings: &Settings, provider: &ProviderSettings, target: &ProviderRef) -> Result<ChatConfig, String> {
    let id = &target.provider;
    let limit = provider.models.get(&target.model).and_then(|m| m.limit.as_ref());
    let mut headers = ExtraHeaders::new();
    for (name, value) in provider.headers.iter().flatten() {
        headers.insert(name, value).map_err(|e| format!("provider '{id}' is disabled: headers: {e}"))?;
    }
    Ok(ChatConfig {
        provider_id: id.clone(),
        base_url: provider.base_url.trim_end_matches('/').to_string(),
        model: target.model.clone(),
        version: version().to_string(),
        headers,
        max_tokens_field: max_tokens_field(provider, &target.model),
        limit_output: limit.and_then(|l| l.output),
        limit_context: limit.and_then(|l| l.context),
        key_source: settings.provider_key(id).ok().flatten().map(|(_, source)| key_label(id, &source)),
        ..ChatConfig::default()
    })
}

/// 模型層 → 供應商層 → 預設：`api.openai.com` 用 `max_completion_tokens`，其他用 `max_tokens`。
fn max_tokens_field(provider: &ProviderSettings, model: &str) -> MaxTokensField {
    let of_model = provider.models.get(model).and_then(|m| m.compatibility.as_ref());
    let chosen = [of_model, provider.compatibility.as_ref()].into_iter().flatten().find_map(|c| c.max_tokens_field.as_ref());
    match chosen {
        Some(ProviderMaxTokensField::MaxTokens) => MaxTokensField::MaxTokens,
        Some(ProviderMaxTokensField::MaxCompletionTokens) => MaxTokensField::MaxCompletionTokens,
        None if oh_my_moda_model::error::endpoint_host(&provider.base_url) == "api.openai.com" => MaxTokensField::MaxCompletionTokens,
        None => MaxTokensField::MaxTokens,
    }
}

fn resolver(settings: &Settings, id: String) -> KeyResolver {
    let settings = settings.clone();
    Arc::new(move || {
        let key = settings.provider_key(&id).map_err(anyhow::Error::msg)?.map(|(value, _)| value);
        crate::api_error::remember(key.as_deref()); // 端點送回金鑰時遮蔽（REQ-315 FR-315-11）
        Ok(key)
    })
}

/// 每個供應商的 headers 以 `ExtraHeaders` 驗證；失敗時回傳啟動警告（訊息只含名稱與原因，不含值）。
pub fn header_validation_warnings(settings: &Settings) -> Vec<String> {
    let mut warnings = Vec::new();
    for (id, provider) in &settings.providers {
        let Some(headers) = &provider.headers else { continue };
        let mut h = ExtraHeaders::new();
        for (name, value) in headers {
            if let Err(e) = h.insert(name, value) {
                warnings.push(format!("provider '{id}' is disabled: headers: {e}"));
                break;
            }
        }
    }
    warnings
}

/// 401 訊息中的金鑰來源名稱（供 doctor 使用，不含金鑰值）。
pub fn key_label(id: &str, source: &KeySource) -> String {
    match source {
        KeySource::ProviderConfig => format!("providers.{id}.apiKey"),
        KeySource::Env(name) => name.clone(),
        _ => "ommd auth login".to_string(),
    }
}

/// 與 CLI 的 `ommd_version()` 相同。
fn version() -> &'static str {
    option_env!("OMMD_VERSION").filter(|v| !v.is_empty()).unwrap_or(env!("CARGO_PKG_VERSION"))
}

#[cfg(test)]
mod tests;
