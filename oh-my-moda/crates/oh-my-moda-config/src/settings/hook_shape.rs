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

/// 檢查命令型 hook 的執行檔是否存在（SA-127 Commit 2）。只檢查會執行的事件與以 `/` 開頭的路徑。
pub(super) fn missing_programs(path: &Path, hooks: &HooksSettings) -> Vec<String> {
    let mut found: Vec<(String, usize, usize, String, &'static str)> = Vec::new();
    for (event, groups) in &hooks.hooks {
        if !hook_events::is_supported(event) {
            continue;
        }
        for (g, group) in groups.iter().enumerate() {
            for (h, hook) in group.hooks.iter().enumerate() {
                if hook.kind != "command" {
                    continue;
                }
                let program = match &hook.args {
                    HookArgs::List(_) => Some(hook.command.clone()),
                    HookArgs::Unset => {
                        let allowed = hook.command.chars().all(
                            |c| c.is_ascii_alphanumeric() || c.is_whitespace() || "_./+@:,=-".contains(c),
                        );
                        if !allowed {
                            continue;
                        }
                        hook.command.split_whitespace().next().map(|s| s.to_string())
                    }
                    HookArgs::Invalid(_) => continue,
                };
                let Some(program) = program else { continue };
                if !program.starts_with('/') {
                    continue;
                }
                if let Some(reason) = check_program(&program) {
                    found.push((event.clone(), g, h, program, reason));
                }
            }
        }
    }
    found.sort_by(|a, b| {
        a.0.cmp(&b.0)
            .then_with(|| a.1.cmp(&b.1))
            .then_with(|| a.2.cmp(&b.2))
    });
    found
        .into_iter()
        .map(|(event, g, h, program, reason)| {
            format!(
                "{}：hooks.{}.{}.hooks.{}.command：{}，這個 hook 執行時會失敗",
                path.display(),
                event,
                g,
                h,
                reason
            )
        })
        .collect()
}

/// 檢查單一執行檔：不存在回 `找不到執行檔`；是目錄或無執行權限回 `不是可執行的檔案`。
#[cfg(unix)]
fn check_program(program: &str) -> Option<&'static str> {
    use std::os::unix::fs::PermissionsExt;
    match std::fs::metadata(program) {
        Ok(meta) => {
            if meta.is_dir() {
                return Some("不是可執行的檔案");
            }
            if meta.permissions().mode() & 0o111 == 0 {
                return Some("不是可執行的檔案");
            }
            None
        }
        Err(_) => Some("找不到執行檔"),
    }
}

/// 非 unix 平台只檢查是否存在。
#[cfg(not(unix))]
fn check_program(program: &str) -> Option<&'static str> {
    if std::fs::metadata(program).is_ok() {
        None
    } else {
        Some("找不到執行檔")
    }
}

#[cfg(test)]
mod tests;
