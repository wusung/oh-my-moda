//! `autoMemoryEnabled` 開關與 `CLAUDE_CODE_DISABLE_AUTO_MEMORY`（SA-178）。
//!
//! 未設＝開啟。候選順序：managed 設定檔最先，接著一般 settings 候選；
//! 第一個設了布林值的檔案勝出，非布林值略過。

use serde_json::Value;
use std::path::PathBuf;

/// settings 鍵名。
pub const KEY: &str = "autoMemoryEnabled";

/// 環境變數：設為 `1`/`true`/`yes`/`on`（不分大小寫）時一律關閉。
pub const ENV_VAR: &str = "CLAUDE_CODE_DISABLE_AUTO_MEMORY";

/// `CLAUDE_CODE_DISABLE_AUTO_MEMORY` 視為關閉的值。
fn is_disabled(v: &str) -> bool {
    matches!(v.trim().to_ascii_lowercase().as_str(), "1" | "true" | "yes" | "on")
}

/// 從候選檔中取第一個設定 `autoMemoryEnabled` 的布林值；非布林值略過。
pub fn read_value(candidates: &[PathBuf]) -> Option<bool> {
    candidates.iter().find_map(|path| {
        let text = crate::link_registry::read_to_string(path).ok()?;
        let json: Value = serde_json::from_str(&text).ok()?;
        json.get(KEY)?.as_bool()
    })
}

/// 純函式：判斷自動帶入 MEMORY.md 是否啟用（測試可不動環境變數）。
pub fn decide(disabled_env: Option<&str>, safe_mode: bool, setting: Option<bool>) -> bool {
    if safe_mode {
        return false;
    }
    if disabled_env.is_some_and(is_disabled) {
        return false;
    }
    setting.unwrap_or(true)
}

/// 目前是否啟用自動帶入 MEMORY.md（未設＝開啟）。
pub fn enabled() -> bool {
    let disabled_env_value = crate::env::lookup_env(ENV_VAR);
    let disabled_env = disabled_env_value.as_deref();
    // `--restricted` 與 safe mode 一樣不讀寫自動記憶（SA-050 裁決 4）。
    let safe_mode = crate::safe_mode::active() || crate::restricted::active();
    let mut candidates: Vec<PathBuf> = Vec::new();
    if let Some(managed) = crate::managed_path::managed_settings_path() {
        candidates.push(managed);
    }
    candidates.extend(crate::autocompact_window::settings_candidates());
    let setting = read_value(&candidates);
    decide(disabled_env, safe_mode, setting)
}

#[cfg(test)]
mod tests;
