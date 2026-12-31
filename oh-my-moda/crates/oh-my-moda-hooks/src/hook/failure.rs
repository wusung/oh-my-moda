//! hook 失敗的描述與 `onFailure: "block"` 的阻擋訊息（SA-311；REQ-145 FR-145-03～05）。
use super::{format_hook_failure, non_empty};
use oh_my_moda_config::settings::{HookCommand, HookOnFailure};
use std::time::Duration;

/// 一次工具事件 hook 失敗。
pub(super) enum HookFailure {
    /// 無法啟動，或 exit code 不是 0／2。
    Failed { code: Option<i32>, stderr: String },
    /// stdout 的 JSON 不合 schema；內容為原因。
    InvalidOutput(String),
    TimedOut(Duration),
}

impl HookFailure {
    /// 放行時給使用者看的細節。
    pub(super) fn detail(&self) -> String {
        match self {
            Self::Failed { code, stderr } => format_hook_failure(*code, stderr),
            Self::InvalidOutput(reason) => reason.clone(),
            Self::TimedOut(limit) => format_hook_failure(None, &timeout_detail(*limit)),
        }
    }

    /// 此 hook 設了 `"block"` 時的 PreToolUse 拒絕理由，否則 `None`。
    pub(super) fn block_reason(&self, tool: &str, hook: &HookCommand) -> Option<String> {
        self.blocking_detail(hook).map(|detail| format!("PreToolUse:{tool} hook error: {detail}"))
    }

    /// 此 hook 設了 `"block"` 時給模型的說明，否則 `None`。
    /// 第一行格式同 Claude Code，第二行起為細節；逾時沒有細節行。
    pub(super) fn blocking_detail(&self, hook: &HookCommand) -> Option<String> {
        if hook.on_failure != HookOnFailure::Block {
            return None;
        }
        let (what, detail) = match self {
            Self::Failed { code, stderr } => {
                let detail = non_empty(stderr.clone()).unwrap_or_else(|| match code {
                    Some(c) => format!("exit code {c}, no stderr output"),
                    None => "no exit code, no stderr output".to_string(),
                });
                ("failed", Some(detail))
            }
            Self::InvalidOutput(reason) => ("failed", Some(reason.clone())),
            Self::TimedOut(_) => ("timed out", None),
        };
        let command = display_name(hook);
        let mut reason = format!("[{command}]: {what}; blocking because onFailure is \"block\"");
        if let Some(detail) = detail {
            reason.push('\n');
            reason.push_str(&detail);
        }
        Some(reason)
    }
}

/// 訊息與日誌中代表一個 hook 的文字：command、HTTP hook 的網址，或（不支援的類型）類型。
pub(super) fn display_name(hook: &HookCommand) -> String {
    match hook.kind.as_str() {
        "http" => crate::http::label(hook),
        kind if hook.command.trim().is_empty() => kind.to_string(),
        _ => hook.command.clone(),
    }
}

pub(crate) fn timeout_detail(limit: Duration) -> String {
    format!("hook timed out after {}s", limit.as_secs_f64())
}

#[cfg(test)]
mod tests;
