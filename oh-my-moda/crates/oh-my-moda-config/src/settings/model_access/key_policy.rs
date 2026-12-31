//! 端點與金鑰的搭配規則（D-242／REQ-184 FR-184-08、09），唯一的判斷處。
//!
//! [`decide`] 本身不做 I/O：各層的值由呼叫端依序提供，它同時決定金鑰、來源與被忽略的變數。
//! 只看端點的來源與主機，不以網址相同推測來源。

use crate::credentials::{KeySource, ResolvedKey};
use crate::printable::printable;

/// Claude Code 的端點變數；端點來自它時，視為使用者指定給 `ANTHROPIC_*` 金鑰的端點。
pub(crate) const ANTHROPIC_BASE_URL: &str = "ANTHROPIC_BASE_URL";
/// 只能送往 Anthropic 端點或 [`ANTHROPIC_BASE_URL`] 的金鑰變數，依優先順序。
pub(crate) const ANTHROPIC_KEY_VARS: [&str; 2] = ["ANTHROPIC_AUTH_TOKEN", "ANTHROPIC_API_KEY"];
/// ommd 自己的金鑰變數，依優先順序；兩個都排在 [`ANTHROPIC_KEY_VARS`] 之前。
pub(crate) const OMMD_KEY_VARS: [&str; 2] = ["OMMD_AUTH_TOKEN", "OMMD_API_KEY"];
pub(crate) const MODA_KEY_VAR: &str = "MODA_API_KEY";

/// 端點由哪個設定決定。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EndpointSource {
    /// 設定檔的 `model.endpoint`。
    Settings,
    OmmdBaseUrl,
    AnthropicBaseUrl,
    /// 內建預設端點。
    Default,
}

/// 模型端點與它的來源；建立用戶端時解析一次，之後的金鑰都針對它決定。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Endpoint {
    pub url: String,
    pub source: EndpointSource,
}

impl Endpoint {
    /// 是否可以使用 `ANTHROPIC_*` 金鑰。
    fn accepts_anthropic_key(&self) -> bool {
        self.source == EndpointSource::AnthropicBaseUrl || is_anthropic_api(&self.url)
    }

    /// 只含主機名稱，已跳脫控制字元；不含使用者資訊、路徑與查詢字串。
    pub fn display_host(&self) -> String {
        let url = url::Url::parse(&self.url).ok();
        printable(url.as_ref().and_then(|u| u.host_str()).unwrap_or("(invalid URL)"))
    }

    /// moda 專用金鑰不得送往 `ANTHROPIC_BASE_URL`（FR-184-09）。
    pub(crate) fn check_key(&self, source: &KeySource) -> Result<(), ModaKeyBlocked> {
        if self.source == EndpointSource::AnthropicBaseUrl && is_moda_only(source) {
            return Err(ModaKeyBlocked { host: self.display_host(), key_source: source.clone() });
        }
        Ok(())
    }
}

/// `https`、主機完全等於 `api.anthropic.com`、連接埠 443。與 reqwest 使用同一個 URL 解析器。
fn is_anthropic_api(url: &str) -> bool {
    url::Url::parse(url).is_ok_and(|u| {
        u.scheme() == "https"
            && u.host_str() == Some("api.anthropic.com") // 解析器已轉為小寫
            && u.port_or_known_default() == Some(443)
    })
}

fn is_moda_only(source: &KeySource) -> bool {
    match source {
        KeySource::ProviderConfig | KeySource::CredentialStore { .. } | KeySource::SetupToken => true,
        KeySource::Env(var) => var == MODA_KEY_VAR,
        KeySource::Config => false,
    }
}

/// 拒絕把 moda 專用金鑰送往 `ANTHROPIC_BASE_URL` 指定的端點。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModaKeyBlocked {
    /// 已跳脫，可直接顯示。
    pub host: String,
    pub key_source: KeySource,
}

impl ModaKeyBlocked {
    /// 訊息中的金鑰來源名稱。
    pub fn key_label(&self) -> &str {
        match &self.key_source {
            KeySource::ProviderConfig => "providers.moda.apiKey",
            KeySource::Config => "model.api_key",
            KeySource::CredentialStore { .. } => "ommd auth login",
            KeySource::Env(var) => var,
            KeySource::SetupToken => "ommd setup-token",
        }
    }
}

impl std::fmt::Display for ModaKeyBlocked {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "Error: not sending your moda API key to {}.\n\
             The model endpoint comes from {ANTHROPIC_BASE_URL}, but the key comes from {}.\n\
             To use this endpoint with ommd, set OMMD_BASE_URL, or model.endpoint in ~/.ommd/settings.json.",
            self.host,
            self.key_label(),
        )
    }
}

impl std::error::Error for ModaKeyBlocked {}

/// 決定的結果。
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Decision {
    /// `None`＝沒有可用的金鑰。
    pub key: Option<ResolvedKey>,
    /// 查到了但不適用於這個端點的變數；前面的來源已有金鑰時為空。
    pub ignored: Vec<&'static str>,
}

impl Decision {
    /// 忽略變數時的提示；沒有忽略時為 `None`。
    pub fn ignored_notice(&self, endpoint: &Endpoint) -> Option<String> {
        (!self.ignored.is_empty()).then(|| {
            format!(
                "warning: 已忽略 {}：模型端點 {} 不是 Anthropic 的端點，也不是由 {ANTHROPIC_BASE_URL} 設定。\
                 請改用 OMMD_API_KEY，或執行 ommd auth login。",
                self.ignored.join("、"),
                endpoint.display_host(),
            )
        })
    }
}

/// 從 `candidates`（依優先順序，空字串視同沒有）選出 `endpoint` 可用的第一把金鑰；選定後不再往下取。
/// 選出的金鑰不得送往該端點時報錯，不改用後面的金鑰。
pub(crate) fn decide(
    endpoint: &Endpoint,
    candidates: impl IntoIterator<Item = ResolvedKey>,
) -> Result<Decision, ModaKeyBlocked> {
    let mut ignored = Vec::new();
    for key in candidates.into_iter().filter(|k| !k.value.is_empty()) {
        if let Some(var) = anthropic_var(&key.source).filter(|_| !endpoint.accepts_anthropic_key()) {
            ignored.push(var);
            continue;
        }
        endpoint.check_key(&key.source)?;
        return Ok(Decision { key: Some(key), ignored });
    }
    Ok(Decision { key: None, ignored })
}

fn anthropic_var(source: &KeySource) -> Option<&'static str> {
    let KeySource::Env(var) = source else { return None };
    ANTHROPIC_KEY_VARS.into_iter().find(|v| v == var)
}

#[cfg(test)]
mod tests;
