//! `McpEvents` 帶 `event`（訂閱）時，在一般權限流程前的一律拒絕檢查（REQ-261 FR-261-05，D-098）。
//! 接在 `loop_/file_gate.rs` 的 `hard_denial` 之後。

use super::{prompt_answer, AgenticLoop};
use oh_my_moda_config::settings::{PermissionMode, PermissionPrompts};
use serde_json::Value;
use std::io::IsTerminal;

impl AgenticLoop {
    /// `McpEvents` 帶 `event` 時的「一律拒絕」檢查。
    /// 回傳 `Some(訊息)` 表示直接拒絕；`None` 表示交給一般核准流程。
    pub(super) fn mcp_event_subscription_denial(&self, tool_name: &str, args: &Value, mode: PermissionMode) -> Option<String> {
        if tool_name != "McpEvents" {
            return None;
        }
        if !args.get("event").is_some_and(|v| !v.is_null()) {
            return None; // 列出不受此閘門約束
        }
        // 1. 子代理無法訂閱。
        if self.is_subagent {
            return Some("Only the main session can subscribe to MCP events.".to_string());
        }
        // 2. bypassPermissions 無法訂閱。
        if mode == PermissionMode::BypassPermissions {
            return Some("Claude cannot subscribe to MCP events in bypassPermissions mode".to_string());
        }
        // 3. 沒有人可以核准（dontAsk / headless / --permission-prompts none / 非終端 / 不可互動）。
        let tty = std::io::stdin().is_terminal();
        if mode == PermissionMode::DontAsk
            || self.settings.permissions.headless
            || self.settings.permissions.prompts == PermissionPrompts::Deny
            || !prompt_answer::decide_interactive(&self.settings, tty)
        {
            return Some("Only a person can approve an MCP event subscription, and nobody can be asked in this session.".to_string());
        }
        // 4. 權限 deny 規則擋下該伺服器（`mcp__<伺服器>`、`mcp__<伺服器>__*`）。
        if let Some(server) = args.get("server").and_then(Value::as_str) {
            if server_is_denied(server, &self.settings.permissions.deny) {
                return Some("A permission rule blocks the MCP server".to_string());
            }
        }
        None
    }
}

/// 伺服器是否被 deny 規則擋下（`mcp__<伺服器>` 或 `mcp__<伺服器>__*`）。
fn server_is_denied(server: &str, deny: &[String]) -> bool {
    let s = server.to_ascii_lowercase();
    let bare = format!("mcp__{s}");
    let pref = format!("{bare}__");
    deny.iter().any(|r| {
        let rr = r.to_ascii_lowercase();
        rr == bare || rr.starts_with(&pref)
    })
}

#[cfg(test)]
mod tests;
