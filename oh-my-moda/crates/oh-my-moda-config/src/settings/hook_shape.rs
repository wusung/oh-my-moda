//! 設定檔中 hook 的結構檢查（SA-127；REQ-118）。原因只描述型別，不回顯設定值（NFR-153-06）。
use super::from_file::sanitize_parse_error;
use super::hook_types::describe;
use super::{HookCommand, HookMatcher};
use serde_json::{Value, json};

/// 事件的值：必須是陣列。
pub(super) fn event_error(groups: &Value) -> Option<String> {
    (!groups.is_array()).then(|| format!("必須是陣列（得到 {}）", found(groups)))
}

/// matcher 群組本身的錯誤；其中的 hook 另外逐一檢查。
pub(super) fn group_error(group: &Value) -> Option<String> {
    let Some(fields) = group.as_object() else {
        return Some(format!("必須是物件（得到 {}）", found(group)));
    };
    if let Some(hooks) = fields.get("hooks").filter(|hooks| !hooks.is_array()) {
        return Some(format!("hooks 必須是陣列（得到 {}）", found(hooks)));
    }
    let mut rest = fields.clone();
    rest.insert("hooks".to_string(), json!([]));
    parse_error::<HookMatcher>(&Value::Object(rest))
}

/// 值的型別名稱：字串顯示「string」（不要「不允許的字串」），其餘沿用 describe。
fn found(value: &Value) -> &'static str {
    if value.is_string() { "string" } else { describe(value) }
}

/// 單一 hook 的錯誤：（欄位, 原因）；欄位是空字串時代表整個 hook。
pub(super) fn hook_error(hook: &Value) -> Option<(&'static str, String)> {
    let Some(fields) = hook.as_object() else {
        return Some(("", format!("必須是物件（得到 {}）", found(hook))));
    };
    let runs_command = fields.get("type").is_none_or(|kind| kind == "command");
    match fields.get("command") {
        Some(Value::String(text)) if text.trim().is_empty() && runs_command && !fields.contains_key("args") => {
            return Some(("command", "不可空白".to_string()));
        }
        Some(Value::String(_)) => {}
        Some(other) => return Some(("command", format!("必須是字串（得到 {}）", found(other)))),
        None if runs_command => return Some(("command", "缺少這個欄位".to_string())),
        None => {}
    }
    parse_error::<HookCommand>(hook).map(|reason| ("", reason))
}

fn parse_error<T: serde::de::DeserializeOwned>(value: &Value) -> Option<String> {
    serde_json::from_value::<T>(value.clone()).err().map(|e| sanitize_parse_error(&e.to_string()))
}

#[cfg(test)]
mod tests;
