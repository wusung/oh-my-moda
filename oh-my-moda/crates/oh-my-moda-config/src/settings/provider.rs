//! 供應商定義與 `provider/model` 名稱解析（REQ-323 第 1a 批，FR-323-01～18）。
//!
//! 欄位驗證在 `definition`、逐一解析在 `parse`、網址檢查在 `url_check`、
//! 設定層合併在 `layers`。
//! 金鑰在 `key`；用戶端由 agent 的 `model_access` 建立。

use super::Settings;
use crate::settings::provider::definition::DEFAULT_PROVIDER;

pub use definition::{API_CHAT_COMPLETIONS, API_RESPONSES, is_valid_provider_id, MaxTokensField as ProviderMaxTokensField, MAX_PROVIDER_ID_LEN, ProviderSettings, ProvidersSettings};
pub use parse::parse_providers_section;
pub use url_check::check_base_url;

pub mod definition;
mod key;
pub mod layers;
pub mod parse;
pub(crate) mod policy;
pub(crate) mod repo_model;
pub mod url_check;

/// 解析出的供應商參照：供應商 id、要送給該供應商的模型名稱、該供應商的端點。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProviderRef {
    /// 供應商 id（`moda` 為預設供應商）。
    pub provider: String,
    /// 送給供應商的模型名稱（`provider/model` 的後段，可再含 `/`；或原字串）。
    pub model: String,
    /// 供應商端點；`None` 表示使用現行預設解析（moda 的 `model.endpoint` / 環境變數 / 內建預設）。
    pub endpoint: Option<String>,
}

/// 以第一個 `/` 切開 `provider/model`；前段與已定義供應商 id 完全相同時才視為供應商，
/// 後段整段是模型名稱（可再含 `/`）。其他情況整個字串照現行方式當作預設供應商的
/// 模型名稱，包括目前含 `/` 的名稱（FR-323-07）。
///
/// 停用的 id 仍算已定義（FR-323-06）：此處回傳該供應商，不退回預設供應商；
/// 選用時由呼叫處依停用原因回錯、結束碼 1。
///
/// FR-323-07：前段是已定義的自訂供應商（不含 `moda`），且後段模型名稱含 `#` 時回錯；
/// `moda/x#y`、`x#y`、未定義的 `openai/x#y` 不受此限。
pub fn resolve_provider(settings: &Settings, model: &str) -> Result<ProviderRef, String> {
    let Some(i) = model.find('/') else {
        return Ok(ProviderRef {
            provider: DEFAULT_PROVIDER.to_string(),
            model: model.to_string(),
            endpoint: None,
        });
    };
    let (prefix, rest) = model.split_at(i);
    let rest = &rest[1..]; // 去掉 `/`
    if prefix == DEFAULT_PROVIDER {
        // NFR-323-03：沒有定義任何自訂供應商（含停用的）時，`moda/x` 整個當作
        // 預設供應商的模型名稱，不切開；只有至少定義了一個自訂供應商時才切開。
        let has_custom = settings
            .providers
            .iter()
            .any(|(id, _)| id != DEFAULT_PROVIDER)
            || settings
                .providers_disabled
                .iter()
                .any(|(id, _)| id != DEFAULT_PROVIDER);
        if !has_custom {
            return Ok(ProviderRef {
                provider: DEFAULT_PROVIDER.to_string(),
                model: model.to_string(),
                endpoint: None,
            });
        }
        return Ok(ProviderRef {
            provider: prefix.to_string(),
            model: rest.to_string(),
            endpoint: None,
        });
    }
    if settings.provider_defined(prefix) {
        // FR-323-07：已定義自訂供應商的模型名稱不得含 `#`；停用中的供應商也算已定義。
        if rest.contains('#') {
            return Err(format!(
                "模型 `{model}`：供應商 `{prefix}` 的模型名稱不得含 `#`"
            ));
        }
        // `moda` 的端點仍用 `model.endpoint`（FR-323-02）；停用的自訂供應商不設端點，
        // 選用時由呼叫處回錯。
        let endpoint = if prefix == DEFAULT_PROVIDER {
            None
        } else {
            settings
                .providers
                .get(prefix)
                .and_then(|p| (!p.base_url.is_empty()).then_some(p.base_url.clone()))
        };
        return Ok(ProviderRef {
            provider: prefix.to_string(),
            model: rest.to_string(),
            endpoint,
        });
    }
    // 前段不是已定義供應商：照現行方式當作預設供應商的模型名稱。
    Ok(ProviderRef {
        provider: DEFAULT_PROVIDER.to_string(),
        model: model.to_string(),
        endpoint: None,
    })
}

#[cfg(test)]
mod tests;
