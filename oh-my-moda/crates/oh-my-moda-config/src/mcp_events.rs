//! MCP 伺服器事件訂閱開關（SA-267／REQ-261 AC-261-01，opt-in Beta，預設關）。
//!
//! 設定鍵：頂層布林 `mcpEventSubscriptions`（預設 `false`）。優先序：managed 層
//! 有設定時以 managed 為準；否則依 `candidate_settings_paths` 順序（自訂檔 →
//! 專案 → 使用者）取第一個有設定的層。非布林值視為未設定。
//!
//! 直接讀磁碟上的設定層（同 `hooks_gate`），不改動 `Settings`。

use std::path::Path;

/// 頂層設定鍵名稱。
pub const SETTING_KEY: &str = "mcpEventSubscriptions";

/// 由 (layer, 設定值) 清單決定事件訂閱是否開啟（純函式）。
pub fn enabled_from_layers(layers: &[(String, serde_json::Value)]) -> bool {
    let flag = |v: &serde_json::Value| v.get(SETTING_KEY).and_then(serde_json::Value::as_bool);
    let managed = layers.iter().filter(|(l, _)| l == "managed").find_map(|(_, v)| flag(v));
    managed
        .or_else(|| layers.iter().filter(|(l, _)| l != "managed").find_map(|(_, v)| flag(v)))
        .unwrap_or(false)
}

/// 讀取 managed 與自訂／專案／使用者設定層。
pub fn enabled() -> bool {
    let mut paths = crate::settings::candidate_settings_paths();
    if let Some(managed) = crate::settings::resolve_managed_settings() {
        paths.push(managed);
    }
    let layers: Vec<(String, serde_json::Value)> = paths
        .into_iter()
        .filter_map(|(layer, path)| read_value(&path).map(|v| (layer, v)))
        .collect();
    enabled_from_layers(&layers)
}

/// 讀取 JSON／YAML 設定檔；不存在或無法解析時回 None。
fn read_value(path: &Path) -> Option<serde_json::Value> {
    let content = crate::link_registry::read_to_string(path).ok()?;
    serde_yaml::from_str::<serde_json::Value>(&content).ok()
}

#[cfg(test)]
mod tests;
