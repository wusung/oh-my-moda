//! `sessionRecap`（REQ-092 FR-092-04）：自動 session recap 開關。
//!
//! 頂層布林鍵，預設 `true`（CC：所有方案預設開啟）。只門限「自動 recap」；
//! 手動 `/recap` 不受影響（REQ-092 開放問題，依 FR-092-04 預設仍可用）。
//! 讀取候選與 `autoCompactWindow` 相同（自訂 → 專案 local → 專案 → 使用者），
//! 第一個設了此鍵（布林）的檔勝出；非布林值略過。

use serde_json::Value;
use std::path::{Path, PathBuf};

/// settings 鍵名。
pub const KEY: &str = "sessionRecap";
/// 未設定時的預設值（FR-092-04：預設開啟）。
pub const DEFAULT_ENABLED: bool = true;

/// 自候選檔中找出第一個把 `sessionRecap` 設為布林的 JSON 檔，回傳（值, 檔案）。
pub fn read_value(candidates: &[PathBuf]) -> Option<(bool, PathBuf)> {
    candidates.iter().find_map(|path| {
        let text = crate::link_registry::read_to_string(path).ok()?;
        let json: Value = serde_json::from_str(&text).ok()?;
        let v = json.get(KEY)?.as_bool()?;
        Some((v, path.clone()))
    })
}

/// 目前是否啟用自動 recap（讀預設候選檔；未設＝預設開啟）。
pub fn enabled() -> bool {
    read_value(&crate::autocompact_window::settings_candidates())
        .map(|(v, _)| v)
        .unwrap_or(DEFAULT_ENABLED)
}

/// 解析開關參數：on/off、true/false、enable/disable、1/0（不分大小寫）。
pub fn parse_toggle(arg: &str) -> Option<bool> {
    match arg.trim().to_ascii_lowercase().as_str() {
        "on" | "true" | "enable" | "enabled" | "1" => Some(true),
        "off" | "false" | "disable" | "disabled" | "0" => Some(false),
        _ => None,
    }
}

/// 寫回位置：已設此鍵的檔（讓變更實際生效），否則 `autocompact_window::default_write_path()`。
pub fn write_path(candidates: &[PathBuf]) -> PathBuf {
    read_value(candidates)
        .map(|(_, p)| p)
        .unwrap_or_else(crate::autocompact_window::default_write_path)
}

/// 把開關寫回 settings：保留檔內其他鍵，只改 `sessionRecap`。
pub fn persist(path: &Path, on: bool) -> anyhow::Result<()> {
    crate::restricted::check_write().map_err(anyhow::Error::msg)?;
    let mut json = match crate::link_registry::read_to_string(path) {
        Ok(text) if !text.trim().is_empty() => serde_json::from_str::<Value>(&text)
            .map_err(|e| anyhow::anyhow!("設定檔不是合法 JSON，未寫入：{}：{e}", path.display()))?,
        _ => serde_json::json!({}),
    };
    let Some(obj) = json.as_object_mut() else {
        anyhow::bail!("設定檔頂層不是 JSON 物件，未寫入：{}", path.display());
    };
    obj.insert(KEY.to_string(), Value::Bool(on));
    if let Some(parent) = path.parent().filter(|p| !p.as_os_str().is_empty()) {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::write(path, serde_json::to_string_pretty(&json)? + "\n")?;
    Ok(())
}

#[cfg(test)]
mod tests;
