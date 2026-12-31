//! 設定檔中 hook 的結構檢查（SA-127；REQ-118）。原因只描述型別，不回顯設定值（NFR-153-06）。
use super::from_file::sanitize_parse_error;
use super::hook_types::describe;
use super::{HookArgs, HookCommand, HookMatcher, HooksSettings, hook_events};
use serde_json::{Value, json};
use std::path::Path;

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

/// 找不到執行檔的 hook，每個一行，依事件與位置排序。只警告，hook 照常載入；不回顯命令。
pub(super) fn missing_programs(path: &Path, hooks: &HooksSettings) -> Vec<String> {
    // 專案層的候選路徑是相對路徑；訊息要顯示完整路徑。
    let path = std::path::absolute(path).unwrap_or_else(|_| path.to_path_buf());
    let mut events: Vec<_> = hooks.hooks.iter().filter(|(event, _)| hook_events::is_supported(event)).collect();
    events.sort_by_key(|(event, _)| *event);
    let mut lines = Vec::new();
    for (event, groups) in events {
        for (g, group) in groups.iter().enumerate() {
            for (h, hook) in group.hooks.iter().enumerate() {
                if let Some(reason) = program(hook).and_then(program_error) {
                    let place = format!("hooks.{event}.{g}.hooks.{h}.command");
                    lines.push(format!("{}：{place}：{reason}，這個 hook 執行時會失敗", path.display()));
                }
            }
        }
    }
    lines
}

/// 以絕對路徑指定的執行檔；含 shell 語法、無法確定時不檢查。
fn program(hook: &HookCommand) -> Option<&str> {
    if hook.kind != "command" {
        return None;
    }
    let plain = |c: char| c.is_ascii_alphanumeric() || c.is_whitespace() || "_./+@:,=-".contains(c);
    let program = match &hook.args {
        HookArgs::List(_) => hook.command.as_str(),
        HookArgs::Unset if hook.command.chars().all(plain) => hook.command.split_whitespace().next()?,
        _ => return None,
    };
    program.starts_with('/').then_some(program)
}

fn program_error(program: &str) -> Option<&'static str> {
    use std::io::ErrorKind::{NotADirectory, NotFound};
    match std::fs::metadata(program) {
        Ok(meta) => (meta.is_dir() || !executable(&meta)).then_some("不是可執行的檔案"),
        Err(e) => matches!(e.kind(), NotFound | NotADirectory).then_some("找不到執行檔"),
    }
}

#[cfg(unix)]
fn executable(meta: &std::fs::Metadata) -> bool {
    use std::os::unix::fs::PermissionsExt;
    meta.permissions().mode() & 0o111 != 0
}

#[cfg(not(unix))]
fn executable(_: &std::fs::Metadata) -> bool {
    true
}

#[cfg(test)]
mod tests;
