//! 系統提示的分段（REQ-310 裁決 12、FR-310-17）：專案指示檔之前、指示檔、指示檔之後。
//!
//! 一般組出來的文字與分段前逐位元組相同（元素順序不變，只是指示檔那一格可替換）。
//! 壓縮後重新載入時只換中間那一段，不做字串搜尋。

use crate::claude_md::rules::ScopedRule;
use crate::subagent::startup::Instructions;
use std::sync::{Arc, RwLock};
use std::sync::atomic::{AtomicBool, Ordering};

/// 專案指示檔區塊的共用儲存。`Agent` 與各迴圈共用，因此 `&self` 即可更新，供後續回合使用。
pub(crate) type ClaudeMdCell = Arc<ClaudeMdStore>;

#[derive(Debug, Default)]
pub(crate) struct ClaudeMdStore {
    block: RwLock<Option<String>>,
    /// 會話開始時帶入的 MEMORY.md（SA-178）；`read_claude_md` 與 `block` 以空白行連接。
    memory: RwLock<Option<String>>,
    /// `omit_memory` 後為 true：子代理不帶入記憶，後續載入也不寫入。
    no_memory: AtomicBool,
    /// 有 `paths` 的規則，碰到符合的檔案時才送出（REQ-182）。
    scoped: RwLock<Arc<Vec<ScopedRule>>>,
    /// 子代理指示檔範圍（REQ-332 FR-332-16）：壓縮後重新載入時自動沿用。
    scope: RwLock<Instructions>,
}

impl ClaudeMdStore {
    pub(crate) fn scoped(&self) -> Arc<Vec<ScopedRule>> {
        self.scoped.read().unwrap_or_else(|e| e.into_inner()).clone()
    }

    pub(crate) fn set_scoped(&self, rules: Vec<ScopedRule>) {
        *self.scoped.write().unwrap_or_else(|e| e.into_inner()) = Arc::new(rules);
    }

    pub(crate) fn scope(&self) -> Instructions {
        *self.scope.read().unwrap_or_else(|e| e.into_inner())
    }

    pub(crate) fn set_scope(&self, scope: Instructions) {
        *self.scope.write().unwrap_or_else(|e| e.into_inner()) = scope;
    }

    /// 寫入記憶區塊；`no_memory` 為 true 時一律清成 `None`（子代理）。
    pub(crate) fn set_memory(&self, mem: Option<String>) {
        if self.no_memory.load(Ordering::SeqCst) {
            *self.memory.write().unwrap_or_else(|e| e.into_inner()) = None;
        } else {
            *self.memory.write().unwrap_or_else(|e| e.into_inner()) = mem;
        }
    }

    /// 子代理不帶入記憶：設定 `no_memory` 並清除現有記憶。
    pub(crate) fn omit_memory(&self) {
        self.no_memory.store(true, Ordering::SeqCst);
        *self.memory.write().unwrap_or_else(|e| e.into_inner()) = None;
    }
}

pub(crate) fn new_claude_md_cell(block: Option<String>) -> ClaudeMdCell {
    Arc::new(ClaudeMdStore {
        block: RwLock::new(block),
        ..Default::default()
    })
}

pub(crate) fn read_claude_md(cell: &ClaudeMdCell) -> Option<String> {
    let block = cell.block.read().unwrap_or_else(|e| e.into_inner()).clone();
    let memory = cell.memory.read().unwrap_or_else(|e| e.into_inner()).clone();
    match (block, memory) {
        (Some(b), Some(m)) => Some(format!("{b}\n\n{m}")),
        (Some(b), None) => Some(b),
        (None, Some(m)) => Some(m),
        (None, None) => None,
    }
}

pub(crate) fn write_claude_md(cell: &ClaudeMdCell, block: Option<String>) {
    *cell.block.write().unwrap_or_else(|e| e.into_inner()) = block;
}

/// 系統提示的三段：指示檔之前、（指示檔）、指示檔之後。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct SystemPromptParts {
    pub before: Vec<String>,
    pub after: Vec<String>,
    /// FR-030-01／02：`--system-prompt[-file]` 取代系統提示時，CLAUDE.md 與動態段落
    /// 改放第一則使用者訊息。`None` 表示現行行為（指示檔放進 system）。
    pub reminder: Option<Vec<String>>,
}

impl SystemPromptParts {
    /// 組成系統提示：`before ++ [指示檔] ++ after`，以 `\n\n` 連接；全空白時為 `None`。
    /// `reminder` 為 `Some` 時不把指示檔放進 system（已放進 reminder）。
    pub(crate) fn render(&self, claude_md: Option<&str>) -> Option<String> {
        let mut elements: Vec<&str> = self.before.iter().map(String::as_str).collect();
        if self.reminder.is_none() {
            if let Some(md) = claude_md {
                elements.push(md);
            }
        }
        elements.extend(self.after.iter().map(String::as_str));
        let joined = elements.join("\n\n");
        (!joined.trim().is_empty()).then_some(joined)
    }

    /// 組成第一則使用者訊息的提醒內容：指示檔在最前，接 `reminder` 各段，以 `\n\n` 連接；
    /// 全空白時回 `None`。
    pub(crate) fn render_reminder(&self, claude_md: Option<&str>) -> Option<String> {
        let Some(reminder) = &self.reminder else { return None };
        let mut elements: Vec<&str> = Vec::new();
        if let Some(md) = claude_md {
            elements.push(md);
        }
        elements.extend(reminder.iter().map(String::as_str));
        let joined = elements.join("\n\n");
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
