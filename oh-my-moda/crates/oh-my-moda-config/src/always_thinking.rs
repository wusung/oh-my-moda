//! `alwaysThinkingEnabled`（D-089）：預設開啟 extended thinking 的開關，對標 Claude Code。
//!
//! 頂層布林鍵，未設＝關閉（不送 `thinking` 參數）。讀取候選與 `sessionRecap` 相同
//! （自訂 → 專案 local → 專案 → 使用者），第一個設了此鍵（布林）的檔勝出；非布林值略過。
//! `MAX_THINKING_TOKENS` 由模型層處理，優先於此設定（`0` 關閉）。

use serde_json::Value;
use std::path::PathBuf;

/// settings 鍵名。
pub const KEY: &str = "alwaysThinkingEnabled";

/// 自候選檔中取第一個布林值。
pub fn read_value(candidates: &[PathBuf]) -> Option<bool> {
    candidates.iter().find_map(|path| {
        let text = crate::link_registry::read_to_string(path).ok()?;
        serde_json::from_str::<Value>(&text).ok()?.get(KEY)?.as_bool()
    })
}

/// 目前是否預設啟用 thinking（未設＝關閉）。
pub fn enabled() -> bool {
    read_value(&crate::autocompact_window::settings_candidates()).unwrap_or(false)
}

#[cfg(test)]
mod tests;
