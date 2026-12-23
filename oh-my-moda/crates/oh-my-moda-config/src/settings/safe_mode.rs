//! safe mode 停用的設定（REQ-051 FR-051-02～04、07，D-174）。
//!
//! safe mode 與一般模式走同一條載入流程，只在各層解析之前移除自訂項目；其餘設定、
//! 權限規則、模式閘門與 managed 政策都照常。新增自訂類設定時，在此加上對應的鍵。

use crate::output_style::BUILTIN_STYLES;
use serde_json::{Map, Value};
use std::path::Path;

/// 任何一層都停用（含 managed）。
const DISABLED_EVERYWHERE: &[&str] = &["keybindings", "skills"];
/// 只有 managed 層保留。
const MANAGED_ONLY: &[&str] = &["hooks", "statusLine"];
/// 頂層的允許清單鍵，效果等同 `permissions.allow`。
const ALLOW_KEYS: &[&str] = &["allowedTools", "allowed_tools"];

/// 從單一設定層的原始物件移除 safe mode 停用的項目；有需要告知使用者的項目時回傳警告。
pub(super) fn strip_disabled(layer: &str, path: &Path, obj: &mut Map<String, Value>) -> Option<String> {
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
    if matches!(layer, "project" | "local") { strip_project_allow(path, obj) } else { None }
}

/// 未信任專案的 allow 規則不得生效。目前設定載入沒有資料夾信任判定（D-113），
/// 無法分辨是否信任，因此 safe mode 一律不採用專案層的 allow；deny／ask 照常。
fn strip_project_allow(path: &Path, obj: &mut Map<String, Value>) -> Option<String> {
    let mut found = false;
    for key in ALLOW_KEYS {
        found |= obj.remove(*key).is_some();
    }
    if let Some(Value::Object(perms)) = obj.get_mut("permissions") {
        found |= perms.remove("allow").is_some();
    }
    found.then(|| format!("safe mode 不採用專案層的 allow 規則：{}", path.display()))
}

#[cfg(test)]
mod tests;
