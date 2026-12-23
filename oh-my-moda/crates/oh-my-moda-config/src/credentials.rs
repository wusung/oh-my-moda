//! REQ-221 FR-221-08／09：模型請求金鑰的單一解析器與憑證庫路徑。
//!
//! 模型請求路徑（`Settings::model_access`）與 `ommd auth status` 都經
//! [`resolve_with`] 決定金鑰來源，確保 status 回報的 `source` 就是實際送出的金鑰來源。
//!
//! 優先順序（FR-221-08）：
//! 1. 設定檔：`providers.<id>.apiKey`（相容舊鍵 `model.api_key`）
//! 2. 憑證庫 `~/.ommd/.credentials.json`（OAuth／裝置碼先於 API key；
//!    相容讀取舊位置 `~/.moda/auth.json`）
//! 3. 環境變數：`OMMD_AUTH_TOKEN` → `OMMD_API_KEY` → `MODA_API_KEY`
//!
//! 本模組只讀憑證庫；寫入（原子化、0600／0700、遷移舊檔）在 `oh_my_moda_agent::auth::store`。

use crate::settings::Settings;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::PathBuf;

/// 第一階段唯一的 provider；所有模型都經 moda 端點（FR-221-06 `activeProvider`）。
pub const DEFAULT_PROVIDER: &str = "moda";
/// 憑證庫目錄（對應 Claude Code 的 `~/.claude`）。
pub const STORE_DIR_NAME: &str = ".ommd";
/// 憑證庫檔名（對應 Claude Code 的 `~/.claude/.credentials.json`）。
pub const STORE_FILE_NAME: &str = ".credentials.json";
/// 舊版憑證庫位置（`~/.moda/auth.json`），讀取時相容、寫入時遷移。
pub const LEGACY_STORE_DIR_NAME: &str = ".moda";
pub const LEGACY_STORE_FILE_NAME: &str = "auth.json";
/// 環境變數層（第 3 層）依序檢查的變數；`MODA_API_KEY` 為舊名相容。
pub const ENV_KEY_VARS: &[&str] = &["OMMD_AUTH_TOKEN", "OMMD_API_KEY", "MODA_API_KEY"];

/// settings 的 `providers.<id>` 區段（FR-221-08 第 1 層）。
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProviderSettings {
    #[serde(default, rename = "apiKey", skip_serializing_if = "String::is_empty")]
    pub api_key: String,
}

/// settings 頂層 `providers`：provider id → 設定。
pub type ProvidersSettings = BTreeMap<String, ProviderSettings>;

/// 金鑰來源（不含金鑰值）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum KeySource {
    /// 設定檔（`providers.<id>.apiKey` 或 `model.api_key`）。
    Config,
    /// 憑證庫；`method` 為存檔中的方法名（`ApiKey`／`OAuth`／`Device`）。
    CredentialStore { method: String },
    /// 環境變數（變數名）。
    Env(String),
}

/// 解析結果：金鑰值（機密，不得印出）＋來源。
#[derive(Clone, PartialEq, Eq)]
pub(crate) struct ResolvedKey {
    pub value: String,
    pub source: KeySource,
}

impl std::fmt::Debug for ResolvedKey {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ResolvedKey").field("value", &"<secret>").field("source", &self.source).finish()
    }
}

/// 憑證庫位置：`~/.ommd/.credentials.json`。
pub fn store_path() -> Option<PathBuf> {
    dirs::home_dir().map(|h| h.join(STORE_DIR_NAME).join(STORE_FILE_NAME))
}

/// 舊版憑證庫位置：`~/.moda/auth.json`。
pub fn legacy_store_path() -> Option<PathBuf> {
    dirs::home_dir().map(|h| h.join(LEGACY_STORE_DIR_NAME).join(LEGACY_STORE_FILE_NAME))
}

/// 讀取用的憑證庫路徑：新位置存在就用新位置，否則退回舊位置（尚未遷移）。
pub fn readable_store_path() -> Option<PathBuf> {
    let new = store_path()?;
    if new.exists() {
        return Some(new);
    }
    legacy_store_path().filter(|p| p.exists()).or(Some(new))
}

/// 從憑證庫 JSON 內容取出 `provider` 的金鑰（OAuth／Device 先於 ApiKey）。
pub fn store_key_from_json(content: &str, provider: &str) -> Option<(String, String)> {
    let v: serde_json::Value = serde_json::from_str(content).ok()?;
    let creds = v.get("credentials")?.as_array()?;
    let pick = |methods: &[&str]| {
        creds.iter().find_map(|c| {
            let method = c.get("method")?.as_str()?;
            let value = c.get("value")?.as_str()?;
            (c.get("provider")?.as_str()? == provider && methods.contains(&method) && !value.is_empty())
                .then(|| (value.to_string(), method.to_string()))
        })
    };
    pick(&["OAuth", "Device"]).or_else(|| pick(&["ApiKey"]))
}

/// 從磁碟憑證庫讀 `provider` 的金鑰（每次重讀，登入／登出後同一 session 立即生效）。
pub(crate) fn store_key(provider: &str) -> Option<(String, String)> {
    let content = std::fs::read_to_string(readable_store_path()?).ok()?;
    store_key_from_json(&content, provider)
}

/// 設定檔層金鑰：`providers.<id>.apiKey` 優先，相容 `model.api_key`。
pub(crate) fn config_key(settings: &Settings, provider: &str) -> Option<String> {
    settings
        .providers
        .get(provider)
        .map(|p| p.api_key.clone())
        .filter(|k| !k.is_empty())
        .or_else(|| Some(settings.model.api_key.clone()).filter(|k| !k.is_empty()))
}

/// 環境變數層金鑰（含 `~/.claude/settings.json` `env` 與舊名後備，見 `env_or_claude`）。
pub(crate) fn env_key() -> Option<(String, String)> {
    ENV_KEY_VARS.iter().find_map(|var| {
        let value = if *var == "MODA_API_KEY" {
            std::env::var(var).ok().filter(|v| !v.is_empty())
        } else {
            crate::settings::env_or_claude(var)
        };
        value.map(|v| (v, var.to_string()))
    })
}

/// FR-221-08 優先順序解析；`store` 由呼叫端提供（請求路徑讀磁碟，status／測試可注入）。
pub(crate) fn resolve_with(
    settings: &Settings,
    provider: &str,
    store: impl FnOnce(&str) -> Option<(String, String)>,
) -> Option<ResolvedKey> {
    if let Some(value) = config_key(settings, provider) {
        return Some(ResolvedKey { value, source: KeySource::Config });
    }
    if let Some((value, method)) = store(provider) {
        return Some(ResolvedKey { value, source: KeySource::CredentialStore { method } });
    }
    env_key().map(|(value, var)| ResolvedKey { value, source: KeySource::Env(var) })
}

/// 只查來源、不回傳金鑰值（`auth status` 用）；解析順序同 [`resolve_with`]。
pub fn key_source_with(
    settings: &Settings,
    provider: &str,
    store: impl FnOnce(&str) -> Option<(String, String)>,
) -> Option<KeySource> {
    resolve_with(settings, provider, store).map(|k| k.source)
}

/// 模型請求用：預設 provider、讀磁碟憑證庫。只供 `Settings::model_access` 使用（D-113）。
pub(crate) fn resolve_model_key(settings: &Settings) -> Option<ResolvedKey> {
    resolve_with(settings, DEFAULT_PROVIDER, store_key)
}

/// `setup-token` 儲存的長效憑證位置：`~/.ommd/token.json`（與憑證庫分離，FR-079-02）。
pub fn setup_token_path() -> Option<PathBuf> {
    dirs::home_dir().map(|h| h.join(STORE_DIR_NAME).join("token.json"))
}

/// 讀取 `setup-token` 儲存的長效憑證；不存在或格式不符回 `None`。
pub(crate) fn setup_token() -> Option<String> {
    setup_token_from_json(&std::fs::read_to_string(setup_token_path()?).ok()?)
}

fn setup_token_from_json(content: &str) -> Option<String> {
    let store: serde_json::Value = serde_json::from_str(content).ok()?;
    store.get("token")?.as_str().filter(|t| !t.is_empty()).map(str::to_string)
}

#[cfg(test)]
mod tests;
