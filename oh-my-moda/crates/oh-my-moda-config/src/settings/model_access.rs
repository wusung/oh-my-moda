//! 模型 endpoint 與金鑰的單一取得函式（D-113／REQ-292 FR-292-01～04）。
//!
//! 專案設定由 repo 內容控制；未信任時不得把使用者的金鑰送到它指定的主機。
//! 金鑰只能經 [`Settings::model_access`] 系列取得，檢查在其中完成，呼叫端無法略過。

use super::layer_merge::Origin;
use super::{env_or_claude, Settings, DEFAULT_MODEL_ENDPOINT};
use crate::credentials::{self, KeySource, DEFAULT_PROVIDER};
use std::path::{Path, PathBuf};

/// 已通過檢查、可以一起使用的 endpoint 與金鑰。
#[derive(Clone, PartialEq, Eq)]
pub struct ModelAccess {
    pub endpoint: String,
    /// `None`＝沒有設定任何金鑰（由請求端回報缺少金鑰）。
    pub api_key: Option<String>,
}

impl std::fmt::Debug for ModelAccess {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let key = self.api_key.as_ref().map(|_| "<secret>");
        f.debug_struct("ModelAccess").field("endpoint", &self.endpoint).field("api_key", &key).finish()
    }
}

/// 拒絕把使用者金鑰送到未信任專案指定的主機。只帶主機名稱，不帶 URL 的其他部分。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EndpointBlocked {
    pub host: String,
    pub settings_file: PathBuf,
    pub folder: PathBuf,
}

impl std::fmt::Display for EndpointBlocked {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "Error: not sending your API key to {}.\n\
             The model endpoint is set by {}, and this folder is not trusted: {}\n\
             To trust it for this run, add --trust-workspace (or set OMMD_TRUST_WORKSPACE=1).\n\
             To always trust it, add the folder path as a line in ~/.config/ommd/trusted-folders.",
            printable(&self.host),
            printable(&self.settings_file.to_string_lossy()),
            printable(&self.folder.to_string_lossy()),
        )
    }
}

impl std::error::Error for EndpointBlocked {}

impl Settings {
    /// Get the effective model endpoint (for display; requests use [`Settings::model_access`]).
    ///
    /// Fallback chain: `model.endpoint` in settings → `OMMD_BASE_URL` (env, legacy
    /// `ANTHROPIC_BASE_URL` honored with a warning; then `~/.claude/settings.json` `env`) →
    /// `None` (callers apply [`DEFAULT_MODEL_ENDPOINT`]).
    pub fn model_endpoint(&self) -> Option<String> {
        if !self.model.endpoint.is_empty() {
            return Some(self.model.endpoint.clone());
        }
        env_or_claude("OMMD_BASE_URL")
    }

    /// The effective endpoint, falling back to [`DEFAULT_MODEL_ENDPOINT`].
    pub fn model_endpoint_or_default(&self) -> String {
        self.model_endpoint().unwrap_or_else(|| DEFAULT_MODEL_ENDPOINT.to_string())
    }

    /// 一起取得 endpoint 與金鑰（FR-221-08 順序：設定檔 → 憑證庫 → 環境變數）。
    pub fn model_access(&self) -> Result<ModelAccess, EndpointBlocked> {
        self.access(|| None)
    }

    /// 同 [`Settings::model_access`]，都沒有金鑰時改用 `setup-token` 儲存的長效憑證（AC-079-03）。
    pub fn model_access_or_setup_token(&self) -> Result<ModelAccess, EndpointBlocked> {
        self.access(credentials::setup_token)
    }

    /// 給定使用者剛輸入的憑證（`setup-token`）時可用的 endpoint。
    /// 該憑證算使用者層，專案檔自帶金鑰也不符合「同一個檔」。
    pub fn endpoint_for_user_credential(&self) -> Result<String, EndpointBlocked> {
        self.check_endpoint(None)?;
        Ok(self.model_endpoint_or_default())
    }

    /// endpoint 尚未受信任時回傳原因（`doctor` 顯示用；沒有金鑰時也會回報）。
    pub fn untrusted_endpoint(&self) -> Option<EndpointBlocked> {
        let source = self.model_key_source();
        self.check_endpoint(source.as_ref().and_then(|s| self.key_file(s))).err()
    }

    /// 生效金鑰的來源；不回傳金鑰值。
    pub fn model_key_source(&self) -> Option<KeySource> {
        credentials::resolve_model_key(self).map(|k| k.source)
    }

    /// 是否因為沒有其他金鑰而使用 `setup-token` 儲存的長效憑證。
    pub fn uses_setup_token(&self) -> bool {
        self.model_key_source().is_none() && credentials::setup_token().is_some()
    }

    fn access(&self, fallback: impl FnOnce() -> Option<String>) -> Result<ModelAccess, EndpointBlocked> {
        let resolved = credentials::resolve_model_key(self);
        let key_file = resolved.as_ref().and_then(|k| self.key_file(&k.source));
        let api_key = match &resolved {
            Some(key) => Some(key.value.clone()),
            None => fallback(),
        };
        if api_key.is_some() {
            self.check_endpoint(key_file)?;
        }
        Ok(ModelAccess { endpoint: self.model_endpoint_or_default(), api_key })
    }

    /// 金鑰來自設定檔時，提供它的檔；順序同 [`credentials::config_key`]。
    fn key_file(&self, source: &KeySource) -> Option<&Path> {
        if *source != KeySource::Config {
            return None;
        }
        let from_provider = self.providers.get(DEFAULT_PROVIDER).is_some_and(|p| !p.api_key.is_empty());
        let origins = &self.model_origins;
        let origin = if from_provider { &origins.provider_key } else { &origins.api_key };
        origin.as_ref().map(|o| o.path.as_path())
    }

    /// FR-292-01 的四項條件；`key_file`＝提供金鑰的設定檔（`None`＝不是來自設定檔）。
    fn check_endpoint(&self, key_file: Option<&Path>) -> Result<(), EndpointBlocked> {
        if self.model.endpoint.is_empty() {
            return Ok(()); // 環境變數或內建預設
        }
        let Some(origin) = self.model_origins.endpoint.as_ref().filter(|o| o.project) else {
            return Ok(());
        };
        let url = url::Url::parse(&self.model.endpoint).ok();
        let folder = &self.model_origins.workspace;
        if key_file == Some(origin.path.as_path())
            || url.as_ref().is_some_and(is_loopback)
            || crate::trust::is_trusted(folder)
        {
            return Ok(());
        }
        let host = url.as_ref().and_then(|u| u.host_str()).unwrap_or("(invalid URL)");
        Err(EndpointBlocked {
            host: host.to_string(),
            settings_file: origin.path.clone(),
            folder: folder.clone(),
        })
    }

    /// 把目前的 `model.endpoint` 標為由 `file`（專案層）提供，供其他 crate 的測試使用。只會讓檢查更嚴格。
    #[doc(hidden)]
    pub fn mark_endpoint_from_project(&mut self, file: &Path) {
        let layer = "project".to_string();
        self.model_origins.endpoint = Some(Origin { layer, path: file.to_path_buf(), project: true });
        self.model_origins.workspace = file.parent().map(Path::to_path_buf).unwrap_or_default();
    }
}

/// 主機是否為 loopback：只有 `localhost`、`127.0.0.0/8`、`::1`。
/// 與 reqwest 使用同一個 URL 解析器，不做字串比對，也不查 DNS。
fn is_loopback(url: &url::Url) -> bool {
    match url.host() {
        Some(url::Host::Domain(name)) => name == "localhost",
        Some(url::Host::Ipv4(ip)) => ip.is_loopback(),
        Some(url::Host::Ipv6(ip)) => ip.is_loopback(),
        None => false,
    }
}

/// 跳脫控制字元與雙向文字控制字元，避免設定值改寫終端機畫面。
fn printable(text: &str) -> String {
    text.chars()
        .flat_map(|c| {
            let bidi = matches!(c, '\u{200e}' | '\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}');
            let escaped: Vec<char> =
                if c.is_control() || bidi { c.escape_default().collect() } else { vec![c] };
            escaped
        })
        .collect()
}

#[cfg(test)]
mod tests;
