//! command hook 的 `args` 欄位（D-209；REQ-311 FR-311-08）。
use crate::settings::{HooksSettings, hook_events};
use serde::{Deserialize, Deserializer};
use serde_json::Value;

/// `args` 欄位。不合法值不讓 `hooks` 區段解析失敗，但該 hook 不得退回只執行 `command`。
#[derive(Debug, Clone, Default, PartialEq)]
pub enum HookArgs {
    /// 沒有這個欄位：`command` 交給 shell 執行。
    #[default]
    Unset,
    /// 有設定（可為空）：不經 shell 直接執行 `command`，每個元素是一個參數。
    List(Vec<String>),
    /// 不是字串陣列（`null` 也算，同 Claude Code）；內容是型別描述，不含設定值（NFR-153-06）。
    Invalid(String),
}

impl From<Value> for HookArgs {
    fn from(value: Value) -> Self {
        let Value::Array(items) = value else { return Self::Invalid(kind(&value).to_string()) };
        let mut list = Vec::with_capacity(items.len());
        for (i, item) in items.into_iter().enumerate() {
            match item {
                Value::String(s) => list.push(s),
                other => return Self::Invalid(format!("{} at index {i}", kind(&other))),
            }
        }
        Self::List(list)
    }
}

impl<'de> Deserialize<'de> for HookArgs {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        Value::deserialize(deserializer).map(Self::from)
    }
}

fn kind(value: &Value) -> &'static str {
    match value {
        Value::Null => "null",
        Value::Bool(_) => "boolean",
        Value::Number(_) => "number",
        Value::String(_) => "string",
        Value::Array(_) => "array",
        Value::Object(_) => "object",
    }
}

/// 每個 `args` 不合法的 command hook 一行警告（依事件名排序）。其他類型不使用這個欄位。
pub(super) fn warnings(hooks: &HooksSettings) -> Vec<String> {
    let mut out = Vec::new();
    // 不支援的事件已由 `hook_events` 警告整個不執行，這裡不重複。
    for (event, groups) in hooks.hooks.iter().filter(|(event, _)| hook_events::is_supported(event)) {
        for hook in groups.iter().flat_map(|g| &g.hooks).filter(|h| h.kind == "command") {
            if let HookArgs::Invalid(got) = &hook.args {
                out.push(format!("hooks.{event}：args 必須是字串陣列（得到 {got}），此 hook 不執行，依 hook 失敗處理"));
            }
        }
    }
    out.sort();
    out
}

#[cfg(test)]
mod tests;
