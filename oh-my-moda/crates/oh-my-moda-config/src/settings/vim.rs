//! Vim 編輯模式設定區段（REQ-077 / FR-077-01～06）。
//!
//! 定義 `vim` 設定區段：`editorMode`（vim／default）與
//! `vimInsertModeRemaps`（雙鍵序列 → "<Esc>"）。所有欄位皆可選、缺省為停用。
//!
//! `vimInsertModeRemaps` 僅從使用者層／`--settings`／managed 設定讀取；專案層
//! `.claude/settings.json`／`settings.local.json` 的映射被忽略（層級規則由
//! settings.rs 的候選路徑與合併邏輯強制；此處僅定義資料結構與純函式，供
//! 編輯器層與子命令使用，並可被單元測試驗證）。

use serde::Deserialize;
use std::collections::HashMap;

/// `vim` 設定區段頂層。
#[derive(Debug, Deserialize, Clone, Default, PartialEq)]
pub struct VimSettings {
    /// 編輯器模式："vim" 啟用 vi 風格模態編輯；缺省 "default" 維持預設行為（FR-077-01）。
    #[serde(default, rename = "editorMode")]
    pub editor_mode: EditorMode,
    /// INSERT 模式下的雙鍵序列映射（兩個可列印字元 → "<Esc>"，FR-077-06）。
    #[serde(default, rename = "vimInsertModeRemaps")]
    pub vim_insert_mode_remaps: HashMap<String, String>,
}

/// 編輯器模式。
#[derive(Debug, Deserialize, Clone, Copy, Default, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum EditorMode {
    #[default]
    Default,
    Vim,
}

/// 解析 `vim_insert_mode_remaps`：僅接受「兩個可列印字元 → "<Esc>"」的項目，
/// 其餘（長度不符、目標不符、不可列印字元）一律忽略（REQ-077 FR-077-06）。
pub fn parse_vim_insert_mode_remaps(
    raw: &[(String, String)],
) -> Vec<(String, String)> {
    raw.iter()
        .filter(|(seq, target)| {
            let len = seq.chars().count();
            len == 2
                && seq.chars().all(|c| c.is_ascii_graphic())
                && target.as_str() == "<Esc>"
        })
        .map(|(seq, target)| (seq.clone(), target.clone()))
        .collect()
}

/// 雙鍵判定窗口：1 秒；逾時或後接其他鍵時兩字元按原意輸入（REQ-077 FR-077-07）。
pub(crate) const VIM_REMAP_WINDOW_MS: u64 = 1_000;

#[cfg(test)]
mod tests;
