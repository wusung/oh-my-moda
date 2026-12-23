//! safe mode 停用的設定（REQ-051 FR-051-02～04、07，D-174）。
//!
//! safe mode 與一般模式走同一條載入流程，只在各層解析之前移除自訂項目；其餘設定、
//! 權限規則、模式閘門與 managed 政策都照常。新增自訂類設定時，在此加上對應的鍵。

use crate::output_style::BUILTIN_STYLES;
use serde_json::{Map, Value};

/// 任何一層都停用（含 managed）。
const DISABLED_EVERYWHERE: &[&str] = &["keybindings", "skills"];
/// 只有 managed 層保留。
const MANAGED_ONLY: &[&str] = &["hooks", "statusLine"];

/// 從單一設定層的原始物件移除 safe mode 停用的項目。
/// 專案層的 allow 規則依資料夾信任判定，與一般模式相同（`layer_merge::project_allow`，AC-051-05）。
pub(super) fn strip_disabled(layer: &str, obj: &mut Map<String, Value>) {
    for key in DISABLED_EVERYWHERE {
        obj.remove(*key);
    }
    let custom_style = |v: &Value| v.as_str().is_none_or(|name| !BUILTIN_STYLES.contains(&name));
    if obj.get("outputStyle").is_some_and(custom_style) {
        obj.remove("outputStyle");
    }
    if layer != "managed" {
        for key in MANAGED_ONLY {
            obj.remove(*key);
        }
    }
}

#[cfg(test)]
mod tests;
