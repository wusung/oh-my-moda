//! Authentication management (REQ-221, M0-M2).
//!
//! Provides the credential store and the authority resolution used by
//! `ommd auth login|logout|status` and by model credential resolution.

pub mod credential;
pub mod store;

pub use credential::{AuthSource, Credential, CredentialMethod, CredentialView};
pub use store::{default_store_path, JsonCredentialStore};

#[cfg(test)]
mod tests;

use crate::auth::store::CredentialStore;
use oh_my_moda_config::settings::Settings;
use std::path::Path;

/// Env var fallback chain for the moda provider (FR-221-08, layer 4).
const ENV_VARS: &[&str] = &["OMMD_AUTH_TOKEN", "OMMD_API_KEY", "MODA_API_KEY"];

pub struct AuthManager {
    store: JsonCredentialStore,
}

impl AuthManager {
    pub fn new() -> anyhow::Result<Self> {
        let path = default_store_path().ok_or_else(|| anyhow::anyhow!("cannot determine home directory"))?;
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

/// D-064：未設定模型時的憑證庫 provider id（與 `ommd auth login` 預設 provider 相同；
/// 這是憑證庫的 provider 鍵，不是送給端點的模型名）。
pub const DEFAULT_AUTH_PROVIDER: &str = "moda";

/// Active provider = the model the current request would use (FR-221-08)；
/// 未設定模型時為 [`DEFAULT_AUTH_PROVIDER`]（D-064：模型不再預設為 "moda"）。
pub fn active_provider(settings: &Settings) -> String {
    settings.resolved_model().unwrap_or_else(|| DEFAULT_AUTH_PROVIDER.to_string())
}

/// Resolve the authoritative auth source for `provider` (FR-221-08 priority).
///
/// Layer 1: settings-specified key.
/// Layer 2: credential store OAuth/device credential.
/// Layer 3: credential store API key.
/// Layer 4: environment variables.
/// Layer 5: none.
pub fn resolve_auth_source(
    settings: &Settings,
    credentials: &[Credential],
    provider: &str,
    config_path: Option<&Path>,
) -> AuthSource {
    // Layer 1: settings-specified key.
    if !settings.model.api_key.is_empty() {
        let path = config_path
            .map(|p| p.to_string_lossy().into_owned())
            .unwrap_or_else(|| "settings".to_string());
        return AuthSource::Config {
            path,
            method: CredentialMethod::ApiKey,
        };
    }
    // Layer 2: credential store OAuth/device.
    if let Some(method) = credentials
        .iter()
        .find(|c| {
            c.provider == provider
                && matches!(c.method, CredentialMethod::OAuth | CredentialMethod::Device)
        })
        .map(|c| c.method)
    {
        return AuthSource::CredentialStore { method };
    }
    // Layer 3: credential store API key.
    if credentials
        .iter()
        .any(|c| c.provider == provider && c.method == CredentialMethod::ApiKey)
    {
        return AuthSource::CredentialStore {
            method: CredentialMethod::ApiKey,
        };
    }
    // Layer 4: environment variables.
    for var in ENV_VARS {
        if std::env::var(var).map(|v| !v.is_empty()).unwrap_or(false) {
            return AuthSource::Env {
                var: var.to_string(),
                method: CredentialMethod::ApiKey,
            };
        }
    }
    AuthSource::None
}
