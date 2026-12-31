//! 設定檔的 `permissions.defaultMode` 無效時只退回這個鍵（REQ-289 FR-289-02），
//! 同檔的 allow、deny、ask 與其他設定照常採用。

use super::PermissionMode;
use serde_json::{Map, Value};

/// 解析失敗清單的一筆（`"鍵：原因"`）；鍵名固定用正式寫法，不回顯設定值（NFR-153-06）。
const FAILURE: &str = "permissions.defaultMode：Invalid value. Expected one of: \"acceptEdits\", \"auto\", \
     \"bypassPermissions\", \"default\", \"dontAsk\", \"plan\"；這個檔案改用 \"default\"，其他設定照常採用";

/// 把無效的模式改為 `default` 並回傳失敗說明；沒有設定或值有效時不更動。
/// 改寫而不是移除：移除會改用較低層的值，寫錯的 `plan` 可能變成使用者層的 `bypassPermissions`。
/// 對已處理過的物件呼叫不會再有失敗。
pub(crate) fn reset(obj: &mut Map<String, Value>) -> Option<String> {
    let perms = obj.get_mut("permissions")?.as_object_mut()?;
    // 與 `normalize_default_mode` 相同：兩個鍵都有時只看 `defaultMode`。
    let key = if perms.contains_key("defaultMode") { "defaultMode" } else { "mode" };
    let value = perms.get_mut(key)?;
    if value.as_str().is_some_and(|s| PermissionMode::from_str_value(s).is_ok()) {
        return None;
    }
    *value = Value::from("default");
    Some(FAILURE.to_string())
}

#[cfg(test)]
mod tests;
