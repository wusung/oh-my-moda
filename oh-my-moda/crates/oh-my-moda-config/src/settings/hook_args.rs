//! command hook 的 `args` 尚未支援的警告（D-201）。ommd 只執行 `command`，參數不會傳入，
//! 把關用的 hook 可能因此無聲放行。只警告，hook 照原樣執行。
//!
//! 暫時措施：D-209 支援 `args` 後，刪除本檔、`hook_args/`、`settings.rs` 的 `mod` 宣告、
//! `layer_merge.rs` 的兩處呼叫、`tests/d201_hook_args.rs` 與 usage.md 的說明。
use super::{hook_events, hook_on_failure};
use serde_json::{Map, Value};
use std::path::Path;

/// 單一設定檔中帶有 `args` 的 command hook，每個事件一行；不印 `args` 內容。
///
/// 不會載入的 hook 不計入；不支援的事件已由 `hook_events` 警告整個不執行，這裡不重複。
pub(super) fn warnings(path: &Path, obj: &Map<String, Value>) -> Vec<String> {
    let mut obj = obj.clone();
    hook_on_failure::drop_invalid(&mut obj);
    let path = std::path::absolute(path).unwrap_or_else(|_| path.to_path_buf());
    let events = obj.get("hooks").and_then(Value::as_object).into_iter().flatten();
    let mut lines: Vec<String> = events
        .filter(|(event, _)| hook_events::is_supported(event))
        .map(|(event, groups)| {
            let handlers = groups.as_array().into_iter().flatten().filter_map(|g| g.get("hooks")?.as_array()).flatten();
            (event, handlers.filter(|hook| loses_args(hook)).count())
        })
        .filter(|(_, count)| *count > 0)
        .map(|(event, count)| {
            format!(
                "{}: hooks.{event}: ommd does not support \"args\"; the arguments are not passed to the command. \
                 Put them in \"command\" instead ({count} hook(s)).",
                path.display()
            )
        })
        .collect();
    lines.sort();
    lines
}

/// command hook 有會遺失的參數；`null` 與空陣列沒有參數可遺失。
fn loses_args(hook: &Value) -> bool {
    let command = hook.get("type").is_none_or(|kind| kind == "command");
    command && hook.get("args").is_some_and(|args| !args.is_null() && args.as_array().is_none_or(|list| !list.is_empty()))
}

#[cfg(test)]
mod tests;
