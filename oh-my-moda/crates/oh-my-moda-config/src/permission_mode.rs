//! D-058：權限模式值與 Claude Code 對齊。
//!
//! Claude Code 值（camelCase）：`default`、`acceptEdits`、`plan`、`bypassPermissions`、`dontAsk`、`auto`。
//! `manual` 等同 `default`。舊寫法照常生效，但會警告（SA-307）：大小寫不符的值、
//! `accept`（等同 `acceptEdits`），以及設定鍵 `permissions.mode`。
//! 設定檔與 `--permission-mode` 共用 [`PermissionMode::from_str_value`]；序列化輸出 camelCase。

use serde::{Deserialize, Deserializer, Serialize};
use serde_json::{Map, Value};
use std::path::Path;

/// Permission mode for the agent.
#[derive(Debug, Serialize, Clone, Copy, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub enum PermissionMode {
    /// Require approval for each tool invocation (Claude Code `default`).
    #[default]
    #[serde(rename = "default")]
    Manual,
    /// Allow the agent to auto-accept tool invocations that are read-only and have no side effects.
    Plan,
    /// 舊值；解析時一律轉為 `AcceptEdits`。
    Accept,
    /// Claude Code `acceptEdits`.
    AcceptEdits,
    /// Claude Code `auto`.
    Auto,
    /// Claude Code `bypassPermissions`.
    BypassPermissions,
    /// Claude Code `dontAsk`.
    DontAsk,
}

/// 錯誤訊息列出的合法值（Claude Code camelCase）。
pub const VALID_PERMISSION_MODES: &str =
    "'default', 'acceptEdits', 'plan', 'bypassPermissions', 'dontAsk', 'auto'";

impl PermissionMode {
    /// 解析權限模式字串（不分大小寫）；失敗時錯誤訊息列出合法值。
    pub fn from_str_value(value: &str) -> Result<Self, String> {
        match value.to_ascii_lowercase().as_str() {
            "default" | "manual" => Ok(Self::Manual),
            "plan" => Ok(Self::Plan),
            "accept" | "acceptedits" => Ok(Self::AcceptEdits),
            "auto" => Ok(Self::Auto),
            "bypasspermissions" => Ok(Self::BypassPermissions),
            "dontask" => Ok(Self::DontAsk),
            _ => Err(format!(
                "invalid permission mode \"{value}\": expected one of {VALID_PERMISSION_MODES}"
            )),
        }
    }

    /// 命令列使用舊寫法時的警告；正式寫法或無效的值為 `None`。
    pub fn flag_deprecation(value: &str) -> Option<String> {
        let current = current_spelling(value)?;
        Some(format!(
            "ommd: warning: `--permission-mode {value}` is deprecated and will be removed in a future release; \
             use `--permission-mode {current}`"
        ))
    }
}

/// 舊寫法對應的正式寫法；`value` 已是正式寫法或無法對應時為 `None`。
fn current_spelling(value: &str) -> Option<&'static str> {
    const CURRENT: [&str; 7] = ["default", "manual", "acceptEdits", "plan", "auto", "dontAsk", "bypassPermissions"];
    if value.eq_ignore_ascii_case("accept") {
        return Some("acceptEdits");
    }
    CURRENT.into_iter().find(|c| c.eq_ignore_ascii_case(value)).filter(|c| *c != value)
}

/// 設定檔使用舊鍵 `permissions.mode` 或舊值時的一行警告。
/// `obj` 須為 [`normalize_default_mode`] 之前的原始物件；值無效時由解析錯誤回報，這裡為 `None`。
pub(crate) fn settings_deprecation(path: &Path, obj: &Map<String, Value>) -> Option<String> {
    let perms = obj.get("permissions")?.as_object()?;
    let old_key = perms.contains_key("mode");
    let value = perms.get("defaultMode").or_else(|| perms.get("mode"))?.as_str()?;
    PermissionMode::from_str_value(value).ok()?;
    let current = current_spelling(value);
    let old = match (old_key, current) {
        (true, _) => "permissions.mode".to_string(),
        (false, Some(_)) => format!("permissions.defaultMode: \"{value}\""),
        (false, None) => return None,
    };
    let current = current.unwrap_or(value);
    Some(format!("{old} 是已棄用的舊寫法，請改為 permissions.defaultMode: \"{current}\"：{}", path.display()))
}

impl<'de> Deserialize<'de> for PermissionMode {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let s = String::deserialize(deserializer)?;
        Self::from_str_value(&s).map_err(serde::de::Error::custom)
    }
}

pub(crate) mod invalid_value;

/// Claude Code 鍵名 `permissions.defaultMode`：存在時覆寫 `permissions.mode`（兩者並存以 `defaultMode` 為準）。
pub fn normalize_default_mode(
    mut obj: Map<String, Value>,
) -> Map<String, Value> {
    if let Some(Value::Object(perms)) = obj.get_mut("permissions") {
        if let Some(v) = perms.remove("defaultMode") {
            perms.insert("mode".to_string(), v);
        }
    }
    obj
}
