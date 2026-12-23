//! `showTurnDuration`（REQ-207 FR-207-06）：回合完成後是否印耗時摘要，對標 Claude Code。
//!
//! 頂層布林鍵，預設 `true`。讀取候選與 `sessionRecap` 相同（自訂 → 專案 local → 專案 → 使用者），
//! 第一個設了此鍵（布林）的檔勝出；非布林值略過。

use serde_json::Value;
use std::path::PathBuf;

/// settings 鍵名。
pub const KEY: &str = "showTurnDuration";

/// 自候選檔中取第一個布林值。
pub fn read_value(candidates: &[PathBuf]) -> Option<bool> {
    candidates.iter().find_map(|path| {
        let text = crate::link_registry::read_to_string(path).ok()?;
        serde_json::from_str::<Value>(&text).ok()?.get(KEY)?.as_bool()
    })
}

/// 目前是否顯示（未設＝顯示）。
pub fn enabled() -> bool {
    read_value(&crate::autocompact_window::settings_candidates()).unwrap_or(true)
}

#[cfg(test)]
mod tests;
