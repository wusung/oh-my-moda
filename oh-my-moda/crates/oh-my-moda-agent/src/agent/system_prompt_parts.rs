//! 系統提示的分段（REQ-310 裁決 12、FR-310-17）：專案指示檔之前、指示檔、指示檔之後。
//!
//! 一般組出來的文字與分段前逐位元組相同（元素順序不變，只是指示檔那一格可替換）。
//! 壓縮後重新載入時只換中間那一段，不做字串搜尋。

use std::sync::{Arc, RwLock};

/// 專案指示檔區塊的共用儲存。`Agent` 與各迴圈共用，因此 `&self` 即可更新，供後續回合使用。
pub(crate) type ClaudeMdCell = Arc<RwLock<Option<String>>>;

pub(crate) fn new_claude_md_cell(block: Option<String>) -> ClaudeMdCell {
    Arc::new(RwLock::new(block))
}

pub(crate) fn read_claude_md(cell: &ClaudeMdCell) -> Option<String> {
    cell.read().unwrap_or_else(|e| e.into_inner()).clone()
}

pub(crate) fn write_claude_md(cell: &ClaudeMdCell, block: Option<String>) {
    *cell.write().unwrap_or_else(|e| e.into_inner()) = block;
}

/// 系統提示的三段：指示檔之前、（指示檔）、指示檔之後。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct SystemPromptParts {
    pub before: Vec<String>,
    pub after: Vec<String>,
}

impl SystemPromptParts {
    /// 組成系統提示：`before ++ [指示檔] ++ after`，以 `\n\n` 連接；全空白時為 `None`。
    pub(crate) fn render(&self, claude_md: Option<&str>) -> Option<String> {
        let joined = self
            .before
            .iter()
            .map(String::as_str)
            .chain(claude_md)
            .chain(self.after.iter().map(String::as_str))
            .collect::<Vec<_>>()
            .join("\n\n");
        (!joined.trim().is_empty()).then_some(joined)
    }
}

/// 迴圈保留的分段來源：壓縮後重新載入指示檔時用（裁決 12）。
#[derive(Debug, Clone)]
pub(crate) struct SystemPromptSource {
    pub parts: SystemPromptParts,
    pub claude_md: ClaudeMdCell,
    pub bare: bool,
}

#[cfg(test)]
mod tests;
