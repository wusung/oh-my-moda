//! REQ-221 FR-221-08／09：模型請求金鑰的單一解析器與憑證庫路徑。
//!
//! 模型請求路徑（`Settings::model_access`）與 `ommd auth status` 都經
//! [`resolve_with`] 決定金鑰來源，確保 status 回報的 `source` 就是實際送出的金鑰來源。
//! 本模組只收集各層的值；哪一把可以送往目前的端點由 `key_policy::decide` 判斷（D-242）。
//!
//! 優先順序（FR-221-08、FR-184-06）：
//! 1. 設定檔：`providers.<id>.apiKey`（相容舊鍵 `model.api_key`）
//! 2. 憑證庫 `~/.ommd/.credentials.json`（OAuth／裝置碼先於 API key；
//!    相容讀取舊位置 `~/.moda/auth.json`）
//! 3. 環境變數：`OMMD_AUTH_TOKEN` → `OMMD_API_KEY` → `ANTHROPIC_AUTH_TOKEN` → `ANTHROPIC_API_KEY`
//!    （後兩個只用於 Anthropic 的端點）→ `MODA_API_KEY`
//! 4. `setup-token` 的長效憑證（只有部分請求路徑使用）
//!
//! 本模組只讀憑證庫；寫入（原子化、0600／0700、遷移舊檔）在 `oh_my_moda_agent::auth::store`。

use crate::settings::key_policy::{self, Decision, Endpoint, ModaKeyBlocked};
use crate::settings::Settings;
use crate::settings_env;
use anyhow;
use std::iter::once_with;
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

/// settings 的 `providers.<id>` 區段與頂層 `providers`：定義在 `crate::settings`（REQ-323 第 1a 批）。
pub use crate::settings::{ProviderSettings, ProvidersSettings};

/// 金鑰來源（不含金鑰值）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum KeySource {
    /// 設定檔的 `providers.<id>.apiKey`。
    ProviderConfig,
    /// 設定檔的 `model.api_key`。
    Config,
    /// 憑證庫；`method` 為存檔中的方法名（`ApiKey`／`OAuth`／`Device`）。
    CredentialStore { method: String },
    /// 環境變數（實際提供值的變數名）。
    Env(String),
    /// `setup-token` 儲存的長效憑證。
    SetupToken,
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
    let path = readable_store_path()?;
    let content = read_complete(|| std::fs::read_to_string(&path)).ok()?;
    store_key_from_json(&content, provider)
}

/// 讀取憑證庫。寫入方原地寫入且讀取方不持鎖（D-375），內容不是完整 JSON 時稍候重讀一次。
pub fn read_complete(mut read: impl FnMut() -> std::io::Result<String>) -> std::io::Result<String> {
    let content = read()?;
    if serde_json::from_str::<serde::de::IgnoredAny>(&content).is_ok() {
        return Ok(content);
    }
    std::thread::sleep(std::time::Duration::from_millis(20));
    read()
}

/// 設定檔層金鑰：`providers.<id>.apiKey` 優先，相容 `model.api_key`。
/// `model.api_key` 僅供預設供應商（`moda`）使用，避免跨供應商洩漏金鑰（FR-323-12）。
pub(crate) fn config_key(settings: &Settings, provider: &str) -> Option<ResolvedKey> {
    let key = |value: &String, source| ResolvedKey { value: value.clone(), source };
    settings
        .providers
        .get(provider)
        .map(|p| key(&p.api_key, KeySource::ProviderConfig))
        .filter(|k| !k.value.is_empty())
        .or_else(|| {
            (provider == DEFAULT_PROVIDER).then_some(key(&settings.model.api_key, KeySource::Config))
                .filter(|k| !k.value.is_empty())
        })
}

/// 決定 `endpoint` 可用的金鑰，並印出必要的提示。`store`、`setup_token` 由呼叫端提供
/// （請求路徑讀磁碟，status／測試可注入）。各來源輪到時才讀取。
/// `run_helper` 為 false 時不執行 `apiKeyHelper`（`auth status` 只查來源，不動態取憑證）。
pub(crate) fn resolve_with(
    settings: &Settings,
    endpoint: &Endpoint,
    provider: &str,
    store: impl FnOnce(&str) -> Option<(String, String)>,
    setup_token: impl FnOnce() -> Option<String>,
    run_helper: bool,
) -> Result<Decision, anyhow::Error> {
    let from_env = |var: &str, value: String| ResolvedKey { value, source: KeySource::Env(var.to_string()) };
    let stored = || {
        let (value, method) = store(provider)?;
        Some(ResolvedKey { value, source: KeySource::CredentialStore { method } })
    };
    // 行程環境已套用設定檔的 `env`（D-145），所以金鑰變數也可以寫在設定檔。
    let env = |var: &str| Some(from_env(var, settings_env::non_empty(var)?));
    let long_lived = || Some(ResolvedKey { value: setup_token()?, source: KeySource::SetupToken });
    // 金鑰來源依供應商隔離（FR-323-12）：非預設供應商不退回 model.api_key、
    // OMMD_*、ANTHROPIC_*、MODA_API_KEY 或 setup-token；這些只供預設供應商使用。
    let env_vars = if provider == DEFAULT_PROVIDER {
        key_policy::OMMD_KEY_VARS
            .into_iter()
            .chain(key_policy::ANTHROPIC_KEY_VARS)
            .collect::<Vec<&str>>()
    } else {
        settings
            .providers
            .get(provider)
            .map(|p| p.env.iter().map(String::as_str).collect::<Vec<&str>>())
            .unwrap_or_default()
    };
    // 段 A：設定檔 → 憑證庫 → 環境變數（OMMD_*、ANTHROPIC_*；不含 MODA_API_KEY 與 setup-token）。
    // 候選來源保持 lazy iterator，不可 collect：collect 會強制評估 store 閉包，導致設定檔已有金鑰時仍讀憑證庫（回歸）。
    // setup-token 排在段 C（MODA_API_KEY 之後），與 main 對 moda 供應商的既有順序一致。
    let pre_helper = config_key(settings, provider)
        .into_iter()
        .chain(once_with(stored).flatten())
        .chain(env_vars.iter().copied().filter_map(env));
    match key_policy::decide(endpoint, pre_helper)? {
        ref decision @ Decision { key: Some(ref key), .. } => {
            if let Some(notice) = decision.ignored_notice(endpoint) {
                crate::env::warn_ignored_key_once(&notice);
            }
            if let KeySource::Env(var) = &key.source {
                settings_env::warn_if_fallback(var);
            }
            return Ok(Decision {
                key: Some(key.clone()),
                ignored: Vec::new(),
            });
        }
        ref decision @ Decision { key: None, ref ignored } if !ignored.is_empty() => {
            // 段 A 把不適用於此端點的 ANTHROPIC_* 標記為忽略；段 C 的候選
            //（MODA_API_KEY、setup-token）不會被 decide 忽略，故此處一次印足（FR-184-08）。
            if let Some(notice) = decision.ignored_notice(endpoint) {
                crate::env::warn_ignored_key_once(&notice);
            }
        }
        Decision { key: None, .. } => {}
    }

    // 段 B：apiKeyHelper（僅在 segment A 無金鑰時執行；失敗不落回 MODA_API_KEY，FR-181-05）。
    if run_helper {
        if let Some(key) = resolve_api_key_helper(settings, endpoint)? {
            return Ok(Decision { key: Some(key), ignored: Vec::new() });
        }
    }

    // 段 C：MODA_API_KEY → setup-token（依 FR-181-08 鏈：apiKeyHelper → MODA_API_KEY）。
    // MODA_API_KEY 與 setup-token 僅預設供應商使用（FR-323-12）；setup-token 排在 MODA_API_KEY 之後，與 main 對
    // moda 供應商的既有順序一致；非預設供應商絕不會誤取 MODA_API_KEY（NFR-181-04）。
    let post_helper = (provider == DEFAULT_PROVIDER)
        .then_some(key_policy::MODA_KEY_VAR)
        .into_iter()
        .filter_map(move |v| env(v))
        .chain(once_with(long_lived).flatten());
    let decision = key_policy::decide(endpoint, post_helper)?;
    if let Some(notice) = decision.ignored_notice(endpoint) {
        crate::env::warn_ignored_key_once(&notice);
    }
    if let Some(KeySource::Env(var)) = decision.key.as_ref().map(|k| &k.source) {
        settings_env::warn_if_fallback(var);
    }
    Ok(decision)
}

/// 依 `apiKeyHelper` 執行 helper 取得憑證（REQ-181）。僅在前面所有來源皆無金鑰時呼叫。
/// 失敗回 `Err`（不落回後續來源，FR-181-05）；來源不允許或未設定回 `Ok(None)`。
#[allow(dead_code)] // endpoint 保留供未來 401／403／JWT 重跑判斷（PR 2，FR-181-04）。
fn resolve_api_key_helper(
    settings: &Settings,
    _endpoint: &Endpoint,
) -> Result<Option<ResolvedKey>, anyhow::Error> {
    let Some(runner) = settings.api_key_helper_runner.as_deref() else {
        return Ok(None);
    };
    match runner.resolve("initial") {
        Ok(Some(key)) => Ok(Some(ResolvedKey {
            value: key,
            source: KeySource::Env("apiKeyHelper".to_string()),
        })),
        Ok(None) => Ok(None),
        Err(e) => Err(anyhow::anyhow!(e)),
    }
}

/// 只查來源、不回傳金鑰值（`auth status` 用）；解析方式同 [`resolve_with`]。
/// 金鑰不得送往目前的端點時仍回報它的來源（`auth status` 照常，FR-184-09）。
pub fn key_source_with(
    settings: &Settings,
    provider: &str,
    store: impl FnOnce(&str) -> Option<(String, String)>,
) -> Option<KeySource> {
    match resolve_with(settings, &settings.endpoint(), provider, store, || None, false) {
        Ok(decision) => decision.key.map(|k| k.source).or_else(|| {
            // 不執行 helper（run_helper = false）：只回報來源，讓 `auth status` 顯示金鑰將從 apiKeyHelper 取得。
            settings.api_key_helper_runner.as_ref().map(|_| KeySource::Env("apiKeyHelper".to_string()))
        }),
        Err(e) => e.downcast_ref::<ModaKeyBlocked>().map(|b| b.key_source.clone()),
    }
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
