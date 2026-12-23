//! 執行前無法得知會到達哪些目錄的刪除目標（REQ-289 FR-289-05 f-2，D-193）。
//!
//! 只看寫法，不看目前展開後的結果；檔案系統在判定之後可能改變。
//! 對標 Claude Code，不分有無引號或跳脫（G 段實測 `"logs/*/*"`）；其他判定仍區分。

use super::expand::components;
use crate::bash_script::{Ch, ShellWord};

fn is_star(ch: &Ch) -> bool {
    ch.c == '*'
}

fn has_pattern(part: &ShellWord) -> bool {
    part.0.iter().any(|c| matches!(c.c, '*' | '?' | '['))
}

/// `word` 已展開大括號與 `~`。`moved` 表示同一個命令先執行過 `cd`、`pushd`。
pub(super) fn is_unpredictable(word: &ShellWord, moved: bool) -> bool {
    if !word.0.is_empty() && word.0.iter().all(|c| c.c == '\\') {
        return true;
    }
    let parts = components(word);
    let Some((last, parents)) = parts.split_last() else { return false };
    // `logs/*/`、`logs/a*/`
    if word.0.last().is_some_and(|c| c.c == '/') && last.0.last().is_some_and(is_star) {
        return true;
    }
    // 最後一層只有 `*`：`logs/*/*`，或 `cd` 之後的 `*`、`a/*`；`**` 在 bash 預設等同 `*`
    let relative = word.0[0].c != '/';
    last.0.iter().all(is_star) && (parents.iter().any(has_pattern) || (moved && relative))
}
