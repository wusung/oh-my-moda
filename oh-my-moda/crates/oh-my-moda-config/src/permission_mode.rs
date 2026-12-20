//! D-058：權限模式值與 Claude Code 對齊。
//!
//! Claude Code 值（camelCase）：`default`、`acceptEdits`、`plan`、`bypassPermissions`、`dontAsk`、`auto`。
//! 舊值仍接受（不分大小寫）：`Manual`／`manual`（＝`default`）、`Accept`／`accept`（ommd 專有）、
//! PascalCase 的 `Plan`、`AcceptEdits`、`Auto`、`BypassPermissions`、`DontAsk`。
//! 設定檔與 `--permission-mode` 共用 [`PermissionMode::from_str_value`]；序列化輸出 camelCase。

use serde::{Deserialize, Deserializer, Serialize};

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
    /// ommd 專有：read-only 與建立檔案／目錄自動放行（無 Claude Code 對應值）。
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
            "accept" => Ok(Self::Accept),
            "acceptedits" => Ok(Self::AcceptEdits),
            "auto" => Ok(Self::Auto),
            "bypasspermissions" => Ok(Self::BypassPermissions),
            "dontask" => Ok(Self::DontAsk),
            _ => Err(format!(
                "invalid permission mode \"{value}\": expected one of {VALID_PERMISSION_MODES}"
            )),
        }
    }
}

impl<'de> Deserialize<'de> for PermissionMode {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let s = String::deserialize(deserializer)?;
        Self::from_str_value(&s).map_err(serde::de::Error::custom)
    }
}

/// Claude Code 鍵名 `permissions.defaultMode`：存在時覆寫 `permissions.mode`（兩者並存以 `defaultMode` 為準）。
pub fn normalize_default_mode(
    mut obj: serde_json::Map<String, serde_json::Value>,
) -> serde_json::Map<String, serde_json::Value> {
    if let Some(serde_json::Value::Object(perms)) = obj.get_mut("permissions") {
        if let Some(v) = perms.remove("defaultMode") {
            perms.insert("mode".to_string(), v);
        }
    }
    obj
}
