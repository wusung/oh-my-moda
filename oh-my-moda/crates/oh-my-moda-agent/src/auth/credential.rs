//! Authentication credential model (REQ-221, M0-M2).
//!
//! Secrets (API key, OAuth token, device token) are persisted to the
//! credential store file with mode 0600. They must never be echoed to
//! stdout/stderr, logs, panic messages, or `auth status` output
//! (NFR-221-01).

use serde::{Deserialize, Serialize};
use std::fmt;

/// Credential store file name, kept under `~/.ommd` (FR-221-09).
pub const CREDENTIAL_FILE_NAME: &str = oh_my_moda_config::credentials::STORE_FILE_NAME;

/// File format version.
pub const CREDENTIAL_FORMAT_VERSION: u32 = 1;

/// Authentication method used to obtain the credential.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CredentialMethod {
    /// A pasted API key (M0 / M1, first stage).
    ApiKey,
    /// OAuth access/refresh token (M4 / M5, second stage).
    OAuth,
    /// Device-code flow token (M3 / M6, second stage).
    Device,
    /// 未登入：無可用的憑證來源（FR-221-06，`method` 輸出為 "none"）。
    None,
}

impl CredentialMethod {
    /// Parse a CLI method string. Returns `None` for unknown values.
    pub fn from_str(s: &str) -> Option<Self> {
        match s {
            "api-key" => Some(CredentialMethod::ApiKey),
            "oauth" => Some(CredentialMethod::OAuth),
            "device" => Some(CredentialMethod::Device),
            _ => None,
        }
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            CredentialMethod::ApiKey => "api-key",
            CredentialMethod::OAuth => "oauth",
            CredentialMethod::Device => "device",
            CredentialMethod::None => "none",
        }
    }
}

/// A single stored credential. `value` is a secret and must not be leaked.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Credential {
    pub provider: String,
    pub method: CredentialMethod,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub account: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expires_at: Option<String>, // RFC 3339
    pub created_at: String,         // RFC 3339
    pub value: String,              // secret
}

impl fmt::Debug for Credential {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Credential")
            .field("provider", &self.provider)
            .field("method", &self.method)
            .field("account", &self.account)
            .field("expires_at", &self.expires_at)
            .field("created_at", &self.created_at)
            .field("value", &"<secret>")
            .finish()
    }
}

/// Non-secret view of a credential, safe for `auth status` output.
/// `method` 序列化為 `api-key`｜`oauth`｜`device`｜none（FR-221-06），而非
/// 列舉變體名；此處僅改輸出表象，不改動 `Credential` 存檔格式。
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize, Debug)]
pub struct CredentialView {
    pub provider: String,
    #[serde(serialize_with = "serialize_method_as_str")]
    pub method: CredentialMethod,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub account: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expires_at: Option<String>,
}

/// 將認證方式序列化為狀態顯示用的小寫連字號字串（FR-221-06）。
fn serialize_method_as_str<S>(
    method: &CredentialMethod,
    serializer: S,
) -> Result<S::Ok, S::Error>
where
    S: serde::Serializer,
{
    serializer.serialize_str(method.as_str())
}

impl Credential {
    pub fn view(&self) -> CredentialView {
        CredentialView {
            provider: self.provider.clone(),
            method: self.method,
            account: self.account.clone(),
            expires_at: self.expires_at.clone(),
        }
    }
}

/// Resolution result for `auth status`: which source is authoritative.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AuthSource {
    /// Settings-specified key (`model.api_key`, or `providers.<id>.apiKey`).
    Config { path: String, method: CredentialMethod },
    /// Credential store (`~/.ommd/.credentials.json`).
    CredentialStore { method: CredentialMethod },
    /// Environment variable.
    Env { var: String, method: CredentialMethod },
    /// No credential configured.
    None,
}

impl AuthSource {
    pub fn logged_in(&self) -> bool {
        !matches!(self, AuthSource::None)
    }

    pub fn method(&self) -> CredentialMethod {
        match self {
            AuthSource::Config { method, .. } => *method,
            AuthSource::CredentialStore { method } => *method,
            AuthSource::Env { method, .. } => *method,
            AuthSource::None => CredentialMethod::None,
        }
    }

    /// Human-readable source label for `auth status` (never a secret value).
    pub fn source_str(&self) -> String {
        match self {
            AuthSource::Config { path, .. } => format!("config:{}", path),
            AuthSource::CredentialStore { .. } => "credential-store".to_string(),
            AuthSource::Env { var, .. } => format!("env:{}", var),
            AuthSource::None => "none".to_string(),
        }
    }
}
