//! 模型 endpoint 與金鑰的單一取得函式（D-113／REQ-292 FR-292-01～04；D-242／REQ-184 FR-184-08、09）。
//!
//! 專案設定由 repo 內容控制；未信任時不得把使用者的金鑰送到它指定的主機。
//! 金鑰只能經 [`Settings::model_access`] 系列取得，檢查在其中完成，呼叫端無法略過。

pub(crate) mod key_policy;

pub use key_policy::{Endpoint, EndpointSource, ModaKeyBlocked};

use super::layer_merge::Origin;
use super::{Settings, DEFAULT_MODEL_ENDPOINT};
use crate::credentials::{self, KeySource, DEFAULT_PROVIDER};
use crate::printable::printable;
use crate::settings_env;
use anyhow;
use key_policy::Decision;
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

/// 不得送出帶金鑰請求的原因。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AccessDenied {
    /// 未信任的專案設定指定了 endpoint（D-113）。
    UntrustedEndpoint(EndpointBlocked),
    /// moda 專用金鑰遇到 `ANTHROPIC_BASE_URL`（D-242）。
    ModaKey(ModaKeyBlocked),
    /// helper 等非端點封鎖的錯誤（REQ-181 apiKeyHelper 失敗）。
    Other(String),
}

impl std::fmt::Display for AccessDenied {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::UntrustedEndpoint(e) => e.fmt(f),
            Self::ModaKey(e) => e.fmt(f),
            Self::Other(s) => write!(f, "{s}"),
        }
    }
}

impl std::error::Error for AccessDenied {}

impl From<EndpointBlocked> for AccessDenied {
    fn from(e: EndpointBlocked) -> Self {
        Self::UntrustedEndpoint(e)
    }
}

impl From<ModaKeyBlocked> for AccessDenied {
    fn from(e: ModaKeyBlocked) -> Self {
        Self::ModaKey(e)
    }
}

impl From<anyhow::Error> for AccessDenied {
    fn from(e: anyhow::Error) -> Self {
        Self::Other(e.to_string())
    }
}

impl Settings {
    /// 生效的 endpoint 與它的來源：`model.endpoint` → `OMMD_BASE_URL` → `ANTHROPIC_BASE_URL`（舊名，警告一次）
    /// → [`DEFAULT_MODEL_ENDPOINT`]。行程環境已套用設定檔的 `env`，同名時設定檔優先（D-145）；
    /// 專案層的 `env` 不套用，所以兩個變數都屬於使用者（REQ-292）。
    pub fn endpoint(&self) -> Endpoint {
        if !self.model.endpoint.is_empty() {
            return Endpoint { url: self.model.endpoint.clone(), source: EndpointSource::Settings };
        }
        for (var, source) in [
            ("OMMD_BASE_URL", EndpointSource::OmmdBaseUrl),
            (key_policy::ANTHROPIC_BASE_URL, EndpointSource::AnthropicBaseUrl),
        ] {
            if let Some(url) = settings_env::non_empty(var) {
                settings_env::warn_if_fallback(var);
                return Endpoint { url, source };
            }
        }
        Endpoint { url: DEFAULT_MODEL_ENDPOINT.to_string(), source: EndpointSource::Default }
    }

    /// The effective endpoint URL, for display; requests use [`Settings::model_access`].
    pub fn model_endpoint_or_default(&self) -> String {
        self.endpoint().url
    }

    /// 一起取得 endpoint 與金鑰（FR-221-08 順序：設定檔 → 憑證庫 → 環境變數）。
    pub fn model_access(&self) -> Result<ModelAccess, AccessDenied> {
        self.access_at(&self.endpoint(), false)
    }

    /// 同 [`Settings::model_access`]，都沒有金鑰時改用 `setup-token` 儲存的長效憑證（AC-079-03）。
    pub fn model_access_or_setup_token(&self) -> Result<ModelAccess, AccessDenied> {
        self.access_at(&self.endpoint(), true)
    }

    /// 取得可以送往 `endpoint` 的金鑰。用戶端的 endpoint 在建立時就固定，之後每次請求都要針對
    /// 同一個 `endpoint` 決定金鑰；重新解析可能得到別的 endpoint，把它的金鑰送到舊的主機。
    pub fn access_at(&self, endpoint: &Endpoint, with_setup_token: bool) -> Result<ModelAccess, AccessDenied> {
        let decision = self.resolve_key(endpoint, with_setup_token).map_err(|e| match e.downcast_ref::<ModaKeyBlocked>() {
            Some(b) => AccessDenied::ModaKey(b.clone()),
            None => AccessDenied::Other(e.to_string()),
        })?;
        let key = decision.key;
        if let Some(key) = &key {
            self.check_endpoint(self.key_file(&key.source))?;
        }
        Ok(ModelAccess { endpoint: endpoint.url.clone(), api_key: key.map(|k| k.value) })
    }

    /// 給定使用者剛輸入的憑證（`setup-token`）時可用的 endpoint。
    /// 該憑證算使用者層，專案檔自帶金鑰也不符合「同一個檔」；它也是 moda 專用金鑰。
    pub fn endpoint_for_user_credential(&self) -> Result<String, AccessDenied> {
        let endpoint = self.endpoint();
        endpoint.check_key(&KeySource::SetupToken)?;
        self.check_endpoint(None)?;
        Ok(endpoint.url)
    }

    /// 模型請求會被拒絕的原因（`doctor` 顯示用；endpoint 尚未受信任時，沒有金鑰也會回報）。
    pub fn endpoint_problem(&self) -> Option<AccessDenied> {
        match self.resolve_key(&self.endpoint(), true) {
            Ok(Decision { key, .. }) => {
                let file = key.as_ref().and_then(|k| self.key_file(&k.source));
                self.check_endpoint(file).err().map(AccessDenied::from)
            }
            Err(e) => Some(match e.downcast_ref::<ModaKeyBlocked>() {
                Some(b) => AccessDenied::ModaKey(b.clone()),
                None => AccessDenied::Other(e.to_string()),
            }),
        }
    }

    /// 是否因為沒有其他金鑰而使用 `setup-token` 儲存的長效憑證。
    pub fn uses_setup_token(&self) -> bool {
        let key = self.resolve_key(&self.endpoint(), true).ok().and_then(|d| d.key);
        key.is_some_and(|k| k.source == KeySource::SetupToken)
    }

    fn resolve_key(&self, endpoint: &Endpoint, with_setup_token: bool) -> Result<Decision, anyhow::Error> {
        let setup_token = || credentials::setup_token().filter(|_| with_setup_token);
        credentials::resolve_with(self, endpoint, DEFAULT_PROVIDER, credentials::store_key, setup_token, true)
    }

    /// 金鑰來自設定檔時，提供它的檔。
    fn key_file(&self, source: &KeySource) -> Option<&Path> {
        let origins = &self.model_origins;
        let origin = match source {
            KeySource::ProviderConfig => &origins.provider_key,
            KeySource::Config => &origins.api_key,
            KeySource::CredentialStore { .. } | KeySource::Env(_) | KeySource::SetupToken => return None,
        };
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
pub(super) fn is_loopback(url: &url::Url) -> bool {
    match url.host() {
        Some(url::Host::Domain(name)) => name == "localhost",
        Some(url::Host::Ipv4(ip)) => ip.is_loopback(),
        Some(url::Host::Ipv6(ip)) => ip.is_loopback(),
        None => false,
    }
}

#[cfg(test)]
mod tests;
