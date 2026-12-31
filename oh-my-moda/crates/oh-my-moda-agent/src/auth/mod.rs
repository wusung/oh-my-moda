//! Authentication management (REQ-221, M0-M2).
//!
//! Provides the credential store and the authority resolution used by
//! `ommd auth login|logout|status` and by model credential resolution.

pub mod chatgpt;
pub mod credential;
pub mod store;

pub use credential::{AuthSource, Credential, CredentialMethod, CredentialView};
pub use store::{default_store_path, JsonCredentialStore};

#[cfg(test)]
mod tests;

use crate::auth::store::CredentialStore;
use oh_my_moda_config::credentials::{self as cfg_creds, KeySource};
use oh_my_moda_config::settings::Settings;
use std::path::Path;

pub use oh_my_moda_config::credentials::DEFAULT_PROVIDER;

pub struct AuthManager {
    store: JsonCredentialStore,
}

impl AuthManager {
    /// Open `~/.ommd/.credentials.json`, migrating a legacy `~/.moda/auth.json` first (FR-221-09).
    pub fn new() -> anyhow::Result<Self> {
        let path = default_store_path().ok_or_else(|| anyhow::anyhow!("cannot determine home directory"))?;
        if let Some(legacy) = cfg_creds::legacy_store_path() {
            store::migrate_legacy_store(&legacy, &path)?;
        }
        let store = JsonCredentialStore::open(&path)?;
        Ok(Self { store })
    }

    pub fn list(&self) -> anyhow::Result<Vec<Credential>> {
        self.store.list()
    }

    pub fn upsert(&mut self, credential: Credential) -> anyhow::Result<()> {
        self.store.upsert(credential)
    }

    pub fn remove_provider(&mut self, provider: &str) -> anyhow::Result<usize> {
        self.store.remove_provider(provider)
    }

    pub fn remove_all(&mut self) -> anyhow::Result<usize> {
        self.store.remove_all()
    }
}

/// Active provider id (FR-221-06): the provider serving the current model.
/// First stage: every model is served through the moda endpoint.
pub fn active_provider(_settings: &Settings) -> String {
    DEFAULT_PROVIDER.to_string()
}

/// Resolve the authoritative auth source for `provider` (FR-221-08 priority).
///
/// Uses the same resolver as the model request path
/// (`oh_my_moda_config::credentials::key_source_with`), so `auth status` always
/// reports the source whose key is actually sent:
/// settings (`providers.<id>.apiKey`／`model.api_key`) > credential store
/// (OAuth/device before API key) > environment variables > none.
pub fn resolve_auth_source(
    settings: &Settings,
    credentials: &[Credential],
    provider: &str,
    config_path: Option<&Path>,
) -> AuthSource {
    let store = |p: &str| {
        let pick = |m: &[CredentialMethod]| {
            credentials
                .iter()
                .find(|c| c.provider == p && m.contains(&c.method) && !c.value.is_empty())
                .map(|c| (c.value.clone(), format!("{:?}", c.method)))
        };
        pick(&[CredentialMethod::OAuth, CredentialMethod::Device]).or_else(|| pick(&[CredentialMethod::ApiKey]))
    };
    match cfg_creds::key_source_with(settings, provider, store) {
        Some(KeySource::ProviderConfig | KeySource::Config) => AuthSource::Config {
            path: config_path
                .map(|p| p.to_string_lossy().into_owned())
                .unwrap_or_else(|| "settings".to_string()),
            method: CredentialMethod::ApiKey,
        },
        Some(KeySource::CredentialStore { method }) => AuthSource::CredentialStore {
            method: match method.as_str() {
                "OAuth" => CredentialMethod::OAuth,
                "Device" => CredentialMethod::Device,
                _ => CredentialMethod::ApiKey,
            },
        },
        Some(KeySource::Env(var)) => AuthSource::Env { var, method: CredentialMethod::ApiKey },
        // `auth status` 不查 `setup-token`（FR-221-06 沒有這種來源），因此不會出現。
        Some(KeySource::SetupToken) | None => AuthSource::None,
    }
}
