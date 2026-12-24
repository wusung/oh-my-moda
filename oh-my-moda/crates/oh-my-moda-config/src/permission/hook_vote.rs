//! PreToolUse hook 的決策在權限判定中的位置（D-196；REQ-004 FR-004-07 第 6～8 步）。

use super::protected::Hit;
use super::ToolClass;
use crate::settings::PermissionMode;

/// 合併後會影響判定的 hook 決策；`deny` 在判定之前就已擋下。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum HookVote {
    #[default]
    None,
    Allow,
    Ask,
}

impl HookVote {
    /// hook 的 `allow` 是否能核准這次呼叫；不能時照沒有決策處理。
    pub(super) fn approves(self, mode: PermissionMode, class: &ToolClass) -> bool {
        self == Self::Allow
            && match class {
                ToolClass::ReadOnly | ToolClass::ReadOnlyOutsideWorkingDirs(_) => true,
                // 執行前無法判斷的刪除：照 allow 規則處理，但 auto 模式要送分類器。
                ToolClass::Guarded { hit: Hit::UnknownRemoval(_), .. } => {
                    !matches!(mode, PermissionMode::Plan | PermissionMode::Auto)
                }
                ToolClass::Guarded { .. } | ToolClass::AlwaysAsk(_) => false,
                _ => mode != PermissionMode::Plan,
            }
    }
}

#[cfg(test)]
mod tests;
