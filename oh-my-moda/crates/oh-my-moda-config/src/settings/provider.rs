//! 供應商定義與 `provider/model` 名稱解析（REQ-323 第 1a 批，FR-323-01～18）。
//!
//! 只負責「設定解析」與「名稱解析」：把模型名稱對應到供應商 id 與該供應商的端點，
//! 並驗證供應商 id 格式。實際送請求（Chat Completions 串流與對應）在第 1b 批；
//! 第 1a 批單獨合入時，選用自訂供應商回「尚未支援」，不送到 moda。

use super::Settings;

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

/// 預設供應商 id（與 `credentials::DEFAULT_PROVIDER` 相同）。
const DEFAULT_PROVIDER: &str = "moda";

/// 供應商 id 的長度上限（FR-323-02）。
const MAX_PROVIDER_ID_LEN: usize = 64;

/// 以第一個 `/` 切開 `provider/model`；前段與已定義供應商 id 完全相同時才視為供應商，
/// 後段整段是模型名稱（可再含 `/`）。其他情況整個字串照現行方式當作預設供應商的
/// 模型名稱，包括目前含 `/` 的名稱（FR-323-07）。
pub fn resolve_provider(settings: &Settings, model: &str) -> ProviderRef {
    let Some(i) = model.find('/') else {
        return ProviderRef {
            provider: DEFAULT_PROVIDER.to_string(),
            model: model.to_string(),
            endpoint: None,
        };
    };
    let (prefix, rest) = model.split_at(i);
    let rest = &rest[1..]; // 去掉 `/`
    if settings.providers.contains_key(prefix) {
        let endpoint = settings
            .providers
            .get(prefix)
            .and_then(|p| (!p.base_url.is_empty()).then_some(p.base_url.clone()));
        return ProviderRef {
            provider: prefix.to_string(),
            model: rest.to_string(),
            endpoint,
        };
    }
    // 前段不是已定義供應商：照現行方式當作預設供應商的模型名稱。
    ProviderRef {
        provider: DEFAULT_PROVIDER.to_string(),
        model: model.to_string(),
        endpoint: None,
    }
}

/// 驗證供應商 id 格式（FR-323-02）：小寫英數、`-`、`_`、`.`，以英數開頭，最長 64 字元。
pub fn is_valid_provider_id(id: &str) -> bool {
    let mut chars = id.chars();
    let Some(first) = chars.next() else { return false };
    // 首字元必須是小寫英數（a-z、0-9），不允許大寫與符號開頭（如 `.acme`、`Acme` 停用）。
    if !first.is_ascii_lowercase() && !first.is_ascii_digit() {
        return false;
    }
    id.len() <= MAX_PROVIDER_ID_LEN
        && id.chars().skip(1).all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-' || c == '_' || c == '.')
}

#[cfg(test)]
mod tests;
