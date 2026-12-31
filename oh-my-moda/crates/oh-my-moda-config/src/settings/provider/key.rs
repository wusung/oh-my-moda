//! 自訂供應商的金鑰（REQ-323 FR-323-12、13）。moda 的金鑰規則在 `settings/model_access.rs`，兩者不互相退回。

use super::DEFAULT_PROVIDER;
use crate::credentials::{self, KeySource};
use crate::settings::Settings;
use crate::settings_env;

impl Settings {
    /// 自訂供應商 `id` 的金鑰與來源：`apiKey` → 憑證庫的同一個 id → `env`。每次呼叫都重新讀取。
    ///
    /// `Ok(None)` 表示照常送出、不帶 `Authorization`；有寫 `env` 卻都沒有值時回錯（本機位址除外）。
    pub fn provider_key(&self, id: &str) -> Result<Option<(String, KeySource)>, String> {
        self.provider_key_with(id, credentials::store_key, settings_env::non_empty)
    }

    pub(super) fn provider_key_with(
        &self,
        id: &str,
        store: impl FnOnce(&str) -> Option<(String, String)>,
        env: impl Fn(&str) -> Option<String>,
    ) -> Result<Option<(String, KeySource)>, String> {
        let provider = self.providers.get(id).filter(|_| id != DEFAULT_PROVIDER);
        let provider = provider.ok_or_else(|| format!("provider '{id}' is not defined"))?;
        if !provider.api_key.is_empty() {
            return Ok(Some((provider.api_key.clone(), KeySource::ProviderConfig)));
        }
        if let Some((value, method)) = store(id) {
            return Ok(Some((value, KeySource::CredentialStore { method })));
        }
        if let Some(found) = provider.env.iter().find_map(|name| Some((env(name)?, KeySource::Env(name.clone())))) {
            return Ok(Some(found));
        }
        let local = url::Url::parse(&provider.base_url).is_ok_and(|url| crate::settings::model_access::is_loopback(&url));
        if provider.env.is_empty() || local {
            return Ok(None);
        }
        Err(format!(
            "no API key for provider '{id}': set {}, or providers.{id}.apiKey in ~/.ommd/settings.json",
            provider.env.join(" or ")
        ))
    }
}

#[cfg(test)]
mod tests;
