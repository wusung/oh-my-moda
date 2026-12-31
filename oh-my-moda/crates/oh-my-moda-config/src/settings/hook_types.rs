//! hook handler 的 `type` 檢查（SA-341；REQ-305 FR-305-16、FR-305-17）。
//!
//! - Claude Code 有、ommd 尚未支援的類型：hook 保留，載入時警告不會執行。
//! - 不明的類型：設定錯誤，由 `hook_on_failure::drop_invalid` 連同 `onFailure` 一起檢查並移除。
//!
//! 兩者都要逐檔處理：各層合併後就不知道 hook 來自哪個檔。
use super::hook_on_failure::HookOnFailure;
use super::{HooksSettings, hook_events};
use serde_json::Value;
use std::collections::BTreeMap;
use std::path::Path;

/// Claude Code 的 hook 類型。
const KNOWN: &[&str] = &["command", "http", "prompt", "agent", "mcp_tool"];
/// ommd 會執行的類型；支援新類型時加在這裡，警告就會消失。
const SUPPORTED: &[&str] = &["command", "http"];
/// `onFailure: "block"` 會擋下動作的事件（REQ-145）；工具執行後的事件只把失敗說明送給模型（SA-346）。
const BLOCKING_EVENT: &str = "PreToolUse";

/// Claude Code 的 hook 類型（ommd 支援與不支援的都算）；不認得的類型是不明類型。
pub fn is_known(kind: &str) -> bool {
    KNOWN.contains(&kind)
}

/// ommd 會執行的 hook 類型。
pub fn is_supported(kind: &str) -> bool {
    SUPPORTED.contains(&kind)
}

/// `type` 不屬於 Claude Code 的類型時回傳值的描述；不回顯內容（NFR-153-06）。
/// 省略 `type` 視為 `command`。
pub(super) fn unknown_type(hook: &Value) -> Option<&'static str> {
    match hook.get("type")? {
        Value::String(s) if KNOWN.contains(&s.as_str()) => None,
        other => Some(describe(other)),
    }
}

/// 不合法值的描述，不含內容。
pub(super) fn describe(value: &Value) -> &'static str {
    match value {
        Value::String(_) => "不允許的字串",
        Value::Null => "null",
        Value::Bool(_) => "boolean",
        Value::Number(_) => "number",
        Value::Array(_) => "array",
        Value::Object(_) => "object",
    }
}

/// 單一設定檔中不支援的 hook，每個（事件、類型）一行，依事件與類型排序。
///
/// `hooks` 須為該檔實際載入的內容（已移除不合法的 hook），未載入的 hook 不警告。
/// 事件本身不支援時由 `hook_events` 警告，這裡不重複。
pub(super) fn unsupported_warnings(path: &Path, hooks: &HooksSettings) -> Vec<String> {
    let mut found: BTreeMap<(&str, &str), (usize, bool)> = BTreeMap::new();
    for (event, groups) in hooks.hooks.iter().filter(|(event, _)| hook_events::is_supported(event)) {
        for hook in groups.iter().flat_map(|g| &g.hooks) {
            if SUPPORTED.contains(&hook.kind.as_str()) {
                continue;
            }
            let (count, blocks) = found.entry((event, &hook.kind)).or_default();
            *count += 1;
            *blocks |= event == BLOCKING_EVENT && hook.on_failure == HookOnFailure::Block;
        }
    }
    // 專案層的候選路徑是相對路徑；訊息要顯示完整路徑。
    let path = std::path::absolute(path).unwrap_or_else(|_| path.to_path_buf());
    let line = |((event, kind), (count, blocks)): ((&str, &str), (usize, bool))| {
        let note = if blocks { " Matching actions are blocked because onFailure is \"block\"." } else { "" };
        format!(
            "{}: hooks.{event}: \"{kind}\" hooks are not supported by ommd and will not run ({count} hook(s)).{note}",
            path.display()
        )
    };
    found.into_iter().map(line).collect()
}

#[cfg(test)]
mod tests;
