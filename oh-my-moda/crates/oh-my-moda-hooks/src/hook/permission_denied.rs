//! `PermissionDenied` 權限拒絕 hook（FR-309-25；REQ-309 第二批）。
//!
//! 只在 auto 模式的權限分類器拒絕工具呼叫時觸發；權限詢問被使用者拒絕、PreToolUse 阻擋、
//! deny 規則命中都不觸發。`hookSpecificOutput.retry: true` 加一則訊息告訴模型可再試；
//! 分類器沒有判定（回應無法解析、另一道安全檢查拒絕分類請求）時忽略。結束碼與 stderr 忽略。
use super::{failure, HookOutcome, HookPaths, Hooks};
use failure::display_name;
use oh_my_moda_config::settings::HookCommand;
use serde_json::{Map, Value, json};
use std::path::Path;

const EVENT: &str = "PermissionDenied";

/// hook 收到的內容；`Option` 沒有值時省略該欄位。
#[derive(Debug, Clone, Copy, Default)]
pub struct PermissionDeniedInput<'a> {
    pub session_id: &'a str,
    pub cwd: &'a str,
    pub paths: HookPaths<'a>,
    pub tool_name: &'a str,
    pub tool_input: &'a Value,
    pub tool_use_id: &'a str,
    /// 拒絕原因。
    pub reason: &'a str,
    /// MCP 伺服器（MCP 呼叫時才帶）。
    pub mcp_server: Option<&'a str>,
}

/// 執行結果。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PermissionDeniedOutcome {
    /// `true` 時告訴模型可再試；不撤銷拒絕。
    pub retry: bool,
    /// 失敗細節；由呼叫端記入 debug log。
    pub failures: Vec<String>,
}

impl Hooks {
    /// 是否有符合的 `PermissionDenied` hook；沒有時呼叫端不必準備輸入（NFR-309-01）。
    pub fn has_permission_denied(&self) -> bool {
        self.configured(EVENT) && !self.matching_hooks(EVENT, "").is_empty()
    }

    /// 執行全部 `PermissionDenied` hook；只採用 `retry`，其餘輸出忽略。
    pub async fn run_permission_denied(&self, input: PermissionDeniedInput<'_>) -> PermissionDeniedOutcome {
        let matched = self.matching_hooks(EVENT, "");
        if matched.is_empty() {
            return PermissionDeniedOutcome::default();
        }
        let mut context = json!({
            "hook_event_name": EVENT,
            "session_id": input.session_id,
            "cwd": input.cwd,
            "tool_name": input.tool_name,
            "tool_input": input.tool_input,
            "tool_use_id": input.tool_use_id,
            "reason": input.reason,
        });
        input.paths.add_to(&mut context);
        if let Some(server) = input.mcp_server { context["mcp_server"] = json!(server); }
        let runs = matched.iter().map(|m| self.run_handler(EVENT, m, &context, self.heartbeat_enabled));
        let mut merged = PermissionDeniedOutcome::default();
        for (matched, outcome) in matched.iter().zip(futures::future::join_all(runs).await) {
            match outcome {
                HookOutcome::Success { stdout } => {
                    if let Some(retry) = retry_field(&stdout) { merged.retry = retry; }
                }
                HookOutcome::Exit2 { stdout, stderr } => {
                    if let Some(retry) = retry_field(&stdout) { merged.retry = retry; }
                    oh_my_moda_config::debug::log_with("hooks", || format!("{EVENT} hook {} exit 2 (ignored)", display_name(&matched.hook)));
                }
                HookOutcome::Exited { code, stdout, stderr } => {
                    if let Some(retry) = retry_field(&stdout) { merged.retry = retry; }
                    merged.failures.push(format!("{EVENT}:{} hook exited with {:?}\n{}", display_name(&matched.hook), code, super::non_empty(stderr).unwrap_or_default()));
                }
                HookOutcome::Failed { code, stderr } => merged.failures.push(format!("{EVENT}:{} hook failed\n{}", display_name(&matched.hook), super::format_hook_failure(code, &stderr))),
                HookOutcome::TimedOut(limit) => merged.failures.push(format!("{EVENT}:{} hook timed out after {:.0}s", display_name(&matched.hook), limit.as_secs())),
            }
            oh_my_moda_config::debug::log_with("hooks", || format!("{EVENT} hook {} ran (retry={})", display_name(&matched.hook), merged.retry));
        }
        merged
    }
}

/// 只採用 `hookSpecificOutput.retry`；純文字或非物件輸出不採用。
fn retry_field(stdout: &str) -> Option<bool> {
    match serde_json::from_str::<Value>(stdout.trim()) {
        Ok(Value::Object(fields)) => match fields.get("hookSpecificOutput").and_then(Value::as_object) {
            None => specific_bool(&fields, "retry"),
            Some(specific) => specific_bool(specific, "retry"),
        },
        _ => None,
    }
}

fn specific_bool(fields: &Map<String, Value>, key: &str) -> Option<bool> {
    fields.get(key).and_then(Value::as_bool)
}

#[cfg(test)]
mod tests;
