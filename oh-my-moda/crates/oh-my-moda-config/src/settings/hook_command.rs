//! 單一 hook 設定（`{"type": "command", "command": "...", "timeout": 30}`）；HTTP 專用欄位見 `http_hook`。
mod args;

pub use args::HookArgs;
use super::HooksSettings;
use super::http_hook::HttpHookFields;
pub use super::hook_on_failure::HookOnFailure;
use serde::{Deserialize, Deserializer};
use serde_json::Value;
use std::time::Duration;

/// Default hook type.
fn default_hook_type() -> String {
    "command".to_string()
}

/// A single hook handler (`{"type": "command", "command": "..."}` or `{"type": "http", "url": "..."}`).
#[derive(Debug, Deserialize, Clone, PartialEq)]
pub struct HookCommand {
    /// Hook type; `command` (the default) and `http` are executed, see `hook_types`.
    #[serde(rename = "type", default = "default_hook_type")]
    pub kind: String,
    /// Shell command executed via `sh -c`; with `args`, the program to execute directly.
    /// Empty commands without `args` are skipped.
    #[serde(default)]
    pub command: String,
    /// 直接執行 `command` 的參數；未設時經 shell 執行（D-209）。
    #[serde(default)]
    pub args: HookArgs,
    /// 逾時秒數；未設或不合法時用事件／類型的預設值（REQ-004 FR-004-06）。
    #[serde(default)]
    pub timeout: HookTimeout,
    /// 失敗時阻擋或放行；非法值在解析前已由 `hook_on_failure::drop_invalid` 移除。
    #[serde(default, rename = "onFailure")]
    pub on_failure: HookOnFailure,
    /// `async: true`：只影響進度訊息（SA-138）；ommd 仍等它執行完。
    #[serde(default, rename = "async")]
    pub background: serde_json::Value,
    /// `if`：尚未支援比對，設了就不能核准（D-405）。型別用 `Value`：寫錯型別時 hook 仍要執行，否則拒絕型
    /// hook 會失效。
    #[serde(default, rename = "if")]
    pub condition: Option<Value>,
    /// `type: "http"` 的欄位（SA-341）。
    #[serde(flatten)]
    pub http: HttpHookFields,
}

impl Default for HookCommand {
    fn default() -> Self {
        Self {
            kind: default_hook_type(),
            command: String::new(),
            args: HookArgs::Unset,
            timeout: HookTimeout::Unset,
            on_failure: HookOnFailure::Continue,
            background: serde_json::Value::Null,
            condition: None,
            http: HttpHookFields::default(),
        }
    }
}

/// `timeout` 欄位（D-112）。不合法值不讓 `hooks` 區段解析失敗，只記下原因供載入時警告。
#[derive(Debug, Clone, Default, PartialEq)]
pub enum HookTimeout {
    /// 未設（或 `null`）。
    #[default]
    Unset,
    /// 大於 0 的秒數，可含小數（同 Claude Code 設定 schema：number、exclusiveMinimum 0）。
    After(Duration),
    /// 不合法值的描述；不含字串內容（NFR-153-06）。
    Invalid(String),
}

impl From<&Value> for HookTimeout {
    fn from(value: &Value) -> Self {
        let kind = match value {
            Value::Null => return Self::Unset,
            Value::Number(n) => {
                // 過大或捨入成 0 的值也算不合法，避免永不逾時或立即逾時。
                return match n.as_f64().map(Duration::try_from_secs_f64) {
                    Some(Ok(d)) if !d.is_zero() => Self::After(d),
                    _ => Self::Invalid(n.to_string()),
                };
            }
            Value::String(_) => "string",
            Value::Bool(_) => "boolean",
            Value::Array(_) => "array",
            Value::Object(_) => "object",
        };
        Self::Invalid(kind.to_string())
    }
}

impl<'de> Deserialize<'de> for HookTimeout {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        Value::deserialize(deserializer).map(|v| Self::from(&v))
    }
}

/// 合併後的欄位警告：`args`。`timeout` 的警告要附檔案路徑，由 `HookLayers::apply` 逐檔產生。
pub(super) fn field_warnings(hooks: &HooksSettings) -> Vec<String> {
    args::warnings(hooks)
}

/// 每個不合法的 `timeout` 一行警告（依事件名排序）。
pub(super) fn timeout_warnings(hooks: &HooksSettings) -> Vec<String> {
    let mut out: Vec<String> = hooks
        .hooks
        .iter()
        .flat_map(|(event, groups)| groups.iter().flat_map(move |g| g.hooks.iter().map(move |h| (event, h))))
        .filter_map(|(event, hook)| match &hook.timeout {
            HookTimeout::Invalid(got) => Some(format!(
                "hooks.{}：timeout 必須是大於 0 的秒數（得到 {got}），已忽略並改用預設值",
                super::hook_events::display_name(event)
            )),
            _ => None,
        })
        .collect();
    out.sort();
    out
}

/// 有帶 `if` 的 hook 的事件，各一行警告（D-405）；不含條件與命令內容。
pub(super) fn condition_warnings(hooks: &HooksSettings) -> Vec<String> {
    let conditional = |(_, groups): &(&String, &Vec<super::HookMatcher>)| {
        groups.iter().flat_map(|g| &g.hooks).any(|h| h.condition.is_some())
    };
    let mut out: Vec<String> = hooks
        .hooks
        .iter()
        .filter(conditional)
        .map(|(event, _)| {
            let event = super::hook_events::display_name(event);
            format!("hooks.{event}：ommd 尚未支援 if 欄位，帶 if 的 hook 照常執行，但不能核准")
        })
        .collect();
    out.sort();
    out
}

#[cfg(test)]
mod tests;
