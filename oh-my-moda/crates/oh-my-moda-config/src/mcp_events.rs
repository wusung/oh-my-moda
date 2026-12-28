//! MCP 伺服器事件訂閱開關（SA-267／REQ-261 AC-261-01，opt-in Beta，預設關）。
//!
//! 開啟順序（前一項有設定就不看後面）：
//! 1. 行程環境變數 `CLAUDE_CODE_EXPERIMENTAL_MCP_EVENTS`（去除前後空白後等於
//!    `1` 才開啟；空白視為未設定；其他非空值視為有設定但關閉，不再讀舊鍵）。
//!    ommd 啟動時，`settings_env::apply()` 已將受採用的層（managed、`--settings`、
//!    使用者）的 `env` 寫進行程環境；專案層與 local 層不採用，因此這裡只讀
//!    行程環境變數，不另外解析設定檔的 `env` 區。
//! 2. 舊設定鍵 `mcpEventSubscriptions`（層級規則沿用 `enabled_from_layers`：managed
//!    優先，非布林視為未設定）。值為 `true` 時開啟，並在 stderr 印一次棄用警告，
//!    點名舊鍵與 `CLAUDE_CODE_EXPERIMENTAL_MCP_EVENTS=1`；整個行程只印一次。
//!    本項不移除舊鍵；移除時機排在之後的版本，不寫版號。
//!
//! 直接讀磁碟上的設定層（舊鍵），不改動 `Settings`。

use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};

/// 頂層設定鍵名稱（舊鍵，已棄用）。
pub const SETTING_KEY: &str = "mcpEventSubscriptions";

/// 行程環境變數名稱（新的開啟方式，與 Claude Code 相同）。
pub const ENABLE_ENV: &str = "CLAUDE_CODE_EXPERIMENTAL_MCP_EVENTS";

/// 事件訂閱開啟的來源。
#[derive(Debug, PartialEq, Eq)]
pub enum EnabledSource {
    /// 未開啟。
    Off,
    /// 由行程環境變數開啟（含啟動時由設定檔 `env` 區寫入的值）。
    Env,
    /// 由舊設定鍵 `mcpEventSubscriptions` 開啟（已棄用）。
    LegacyKey,
}

/// 由 (layer, 設定值) 清單決定事件訂閱是否開啟（純函式，不變）。
pub fn enabled_from_layers(layers: &[(String, serde_json::Value)]) -> bool {
    let flag = |v: &serde_json::Value| v.get(SETTING_KEY).and_then(serde_json::Value::as_bool);
    let managed = layers.iter().filter(|(l, _)| l == "managed").find_map(|(_, v)| flag(v));
    managed
        .or_else(|| layers.iter().filter(|(l, _)| l != "managed").find_map(|(_, v)| flag(v)))
        .unwrap_or(false)
}

/// 依行程環境變數與舊鍵判定開啟來源（純函式）。
///
/// `env` 為行程環境變數 `CLAUDE_CODE_EXPERIMENTAL_MCP_EVENTS` 的值；
/// `layers` 為設定層清單（僅在環境變數未設定時才檢查舊鍵）。
pub fn enabled_source(env: Option<&str>, layers: &[(String, serde_json::Value)]) -> EnabledSource {
    // 步驟 1：行程環境變數。
    if let Some(source) = env_var_source(env.and(None::<&str>)) {
        return source;
    }
    // 步驟 2：舊設定鍵。
    if enabled_from_layers(layers) {
        return EnabledSource::LegacyKey;
    }
    EnabledSource::Off
}

/// 解析行程環境變數的開啟來源；未設定時回 None。
fn env_var_source(env: Option<&str>) -> Option<EnabledSource> {
    let trimmed = match env {
        None => return None,
        Some(s) => s.trim(),
    };
    if trimmed.is_empty() {
        return None;
    }
    if trimmed == "1" {
        return Some(EnabledSource::Env);
    }
    // 有設定但非 "1"：關閉，不再讀舊鍵。
    Some(EnabledSource::Off)
}

/// 僅供 `enabled()` 用：舊鍵棄用警告是否已印過（整個行程只印一次）。
static LEGACY_KEY_WARNED: AtomicBool = AtomicBool::new(false);

/// 讀取 managed 與自訂／專案／使用者設定層，並判定是否開啟。
pub fn enabled() -> bool {
    let mut paths = crate::settings::candidate_settings_paths();
    if let Some(managed) = crate::settings::resolve_managed_settings() {
        paths.push(managed);
    }
    let layers: Vec<(String, serde_json::Value)> = paths
        .into_iter()
        .filter_map(|(layer, path)| read_value(&path).map(|v| (layer, v)))
        .collect();
    let env = std::env::var(ENABLE_ENV).ok();
    match enabled_source(env.as_deref(), &layers) {
        EnabledSource::Off => false,
        EnabledSource::Env => true,
        EnabledSource::LegacyKey => {
            if !LEGACY_KEY_WARNED.swap(true, Ordering::SeqCst) {
                crate::terminal_output::print(|| {
                    eprintln!(
                        "warning: settings key \"{}\" is deprecated and will be removed in a \
                         later version; use {}={} instead",
                        SETTING_KEY, ENABLE_ENV, "1"
                    );
                });
            }
            true
        }
    }
}

/// 讀取 JSON／YAML 設定檔；不存在或無法解析時回 None。
fn read_value(path: &Path) -> Option<serde_json::Value> {
    let content = crate::link_registry::read_to_string(path).ok()?;
    serde_yaml::from_str::<serde_json::Value>(&content).ok()
}

#[cfg(test)]
mod tests;
