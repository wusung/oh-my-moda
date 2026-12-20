//! REQ-043：`--permission-prompts <target>`（誰回答權限提示）與 Claude Code 對齊。
//!
//! Claude Code 值：`host`（預設；SDK host 或 `--permission-prompt-tool` 回答）、
//! `none`（沒有人回答，需要提示的呼叫一律自動拒絕）。
//! 舊值（PM OQ-1 選 B，一版過渡）：`user`→`host`、`deny`→`none`、`auto`（自動核准）；
//! CLI 使用舊值時在 stderr 印 deprecation（[`PermissionPrompts::deprecation`]）。
//! 內部變體名沿用舊名：`User`＝`host`、`Deny`＝`none`、`Auto`＝舊 `auto`。

use serde::{Deserialize, Deserializer};

/// Who answers permission prompts for the agent.
///
/// This is independent of [`crate::permission_mode::PermissionMode`]: the mode
/// decides *whether* a prompt is needed; this setting decides *who answers* it.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum PermissionPrompts {
    /// `host`（預設）：互動模式由終端使用者回答；`--print` 由 `--permission-prompt-tool`
    /// 回答，沒有 handler 時直接拒絕（tool_result「needs approval」）。舊值 `user`。
    #[default]
    User,
    /// 舊值 `auto`（已棄用）：需要提示的呼叫自動核准（deny 規則仍優先）。
    Auto,
    /// `none`：沒有人回答，需要提示的呼叫一律自動拒絕。舊值 `deny`。
    Deny,
}

/// 錯誤訊息列出的合法值（Claude Code）。
pub const VALID_PERMISSION_PROMPTS: &str = "host, none";

/// REQ-043 FR-043-02 / NFR-043-02：`none` 拒絕時回給模型的 tool_result（對標 CC 2.1.353 P3）。
pub const NONE_DENIED_MESSAGE: &str = "Permission for this tool use was denied. It requires approval, \
and this session has no approval surface — nobody can answer a permission prompt here — so it was \
denied automatically. The action was NOT performed; do not claim it succeeded, and do not retry it.";

/// FR-043-04：解析 `--permission-prompt-tool` 的 `mcp__<server>__<tool>`；格式不符回 `None`。
pub fn split_prompt_tool(name: &str) -> Option<(&str, &str)> {
    let (server, tool) = name.strip_prefix("mcp__")?.split_once("__")?;
    (!server.is_empty() && !tool.is_empty()).then_some((server, tool))
}

impl PermissionPrompts {
    /// All targets, in canonical order.
    pub const ALL: [PermissionPrompts; 3] =
        [PermissionPrompts::User, PermissionPrompts::Auto, PermissionPrompts::Deny];

    /// Parse a target value (case-insensitive). Accepts `host`／`none` and the
    /// deprecated aliases `user`／`auto`／`deny`. `Err` lists the valid values.
    pub fn from_str_value(value: &str) -> Result<Self, String> {
        match value.to_ascii_lowercase().as_str() {
            "host" | "user" => Ok(PermissionPrompts::User),
            "none" | "deny" => Ok(PermissionPrompts::Deny),
            "auto" => Ok(PermissionPrompts::Auto),
            _ => Err(format!(
                "invalid permission-prompts target '{value}': allowed choices are {VALID_PERMISSION_PROMPTS}"
            )),
        }
    }

    /// AC-043-08：舊值的 deprecation 文字（含替代寫法）；`host`／`none` 回 `None`。
    pub fn deprecation(value: &str) -> Option<String> {
        let replacement = match value.to_ascii_lowercase().as_str() {
            "user" => "use `--permission-prompts host` or omit the flag",
            "deny" => "use `--permission-prompts none`",
            "auto" => "use `--permission-mode bypassPermissions`",
            _ => return None,
        };
        Some(format!(
            "ommd: warning: `--permission-prompts {value}` is deprecated and will be removed in a future release; {replacement}"
        ))
    }

    /// Canonical string form (Claude Code value; `auto` for the deprecated target).
    pub fn as_str(&self) -> &'static str {
        match self {
            PermissionPrompts::User => "host",
            PermissionPrompts::Auto => "auto",
            PermissionPrompts::Deny => "none",
        }
    }
}

impl std::fmt::Display for PermissionPrompts {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for PermissionPrompts {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let s = String::deserialize(deserializer)?;
        Self::from_str_value(&s).map_err(serde::de::Error::custom)
    }
}

#[cfg(test)]
mod tests;
