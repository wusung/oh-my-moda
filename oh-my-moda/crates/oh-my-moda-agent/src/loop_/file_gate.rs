//! D-148：檔案工具的路徑只在判定端正規化一次，放行後以同一個路徑執行。

use super::{rule_decision, AgenticLoop};
use crate::tool::file_access::FileTarget;
use crate::tool::{worktree_access, HiddenPaths, Tool};
use oh_my_moda_config::path_rules::{self, Roots};
use oh_my_moda_config::permission_rules::RuleDecision;
use serde_json::Value;
use std::path::PathBuf;
use std::sync::Arc;

pub(super) fn cwd_and_home() -> (PathBuf, Option<PathBuf>) {
    (std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")), std::env::var_os("HOME").map(PathBuf::from))
}

/// 路徑規則的起點。
pub(super) fn roots() -> Roots {
    let (cwd, home) = cwd_and_home();
    Roots::current(&cwd, home.as_deref())
}

/// Bash 規則比對的主要參數。
pub(super) fn bash_command(tool_name: &str, args: &Value) -> Option<String> {
    (tool_name == "bash").then(|| args.get("command").and_then(Value::as_str).map(str::to_string)).flatten()
}

impl AgenticLoop {
    /// 本次呼叫存取的檔案；不是檔案工具時為 `None`。
    pub(super) fn file_target(&self, tool_name: &str, args: &Value) -> Option<FileTarget> {
        let (cwd, home) = cwd_and_home();
        FileTarget::resolve(self.tools.get(tool_name)?.as_ref(), args, &cwd, home.as_deref())
    }

    /// 不受規則與權限模式影響的拒絕：工作目錄圍欄（REQ-172），以及無法解析的檔案路徑（SA-321）。
    pub(super) fn hard_denial(&self, tool_name: &str, args: &Value, target: Option<&FileTarget>) -> Option<String> {
        self.block_denial(tool_name, args).or_else(|| path_rules::unresolvable(target?.access().path))
    }

    /// 以目前的檔案系統重驗：路徑無法解析或命中 deny 規則時回傳拒絕訊息。
    fn denied_now(&self, tool_name: &str, args: &Value, target: &FileTarget) -> Option<String> {
        if let Some(reason) = path_rules::unresolvable(target.access().path) {
            return Some(reason);
        }
        let mapped = oh_my_moda_hooks::claude_tool_name(tool_name);
        let rule = rule_decision::evaluate(tool_name, args, &self.settings, None, &mapped, None, Some(target));
        let RuleDecision::Deny(text) = &rule else { return None };
        let reason = format!("permission denied by settings: {mapped}({}) 命中 deny 規則 \"{text}\"", target.raw());
        Some(rule_decision::explained(reason, &rule, Some(target)))
    }

    /// 核准之後、執行之前的檢查。`target` 是判定過的檔案；參數在核准時被改過（prompt tool 的
    /// `updatedInput`、全域參數）時重新解析並重驗 deny。hook 執行後再驗一次，因為它可能把檔案換成連結。
    /// 回傳要執行的檔案，或（loop guard 紀錄, 給模型的拒絕訊息）。
    pub(super) async fn check_before_run(
        &self,
        tool_name: &str,
        judged_args: &Value,
        args: &Value,
        target: Option<FileTarget>,
        render_tool_events: bool,
    ) -> Result<Option<FileTarget>, (String, String)> {
        let denied = |msg: String| (format!("denied: {msg}"), msg);
        let target = if args == judged_args { target } else { self.file_target(tool_name, args) };
        if args != judged_args {
            if let Some(msg) = target.as_ref().and_then(|t| self.denied_now(tool_name, args, t)) {
                return Err(denied(msg));
            }
        }
        let args = target.as_ref().map_or_else(|| args.clone(), |t| t.gate_args(args));
        // REQ-189 FR-189-04/09：worktree 內部存取隔離（不得寫入同一 repo 的其他 linked worktree）。
        if let Some(msg) = worktree_access::deny_message(tool_name, &args, &self.settings) {
            return Err(denied(msg));
        }
        // PreToolUse hooks run before dispatch; a deny blocks execution entirely.
        if let Some(msg) = self.pre_tool_hook_denial(tool_name, &args, render_tool_events).await {
            return Err((format!("denied by hook: {msg}"), msg));
        }
        match target.as_ref().and_then(|t| self.denied_now(tool_name, &args, t)) {
            Some(msg) => Err(denied(msg)),
            None => Ok(target),
        }
    }

    /// 執行工具；檔案工具以判定過的路徑開檔，搜尋與列出略過 deny `Read(路徑)` 的檔案與工作目錄圍欄外的檔案。
    pub(super) async fn run_tool(&self, tool: &Arc<dyn Tool>, name: &str, args: Value, target: Option<&FileTarget>) -> anyhow::Result<Value> {
        let Some(target) = target else {
            return self.invoke_fenced(name, &args, tool.invoke(args.clone())).await;
        };
        let hidden = HiddenPaths::new(&self.settings.permissions, &roots());
        self.invoke_fenced(name, &target.gate_args(&args), target.invoke(tool.as_ref(), &args, &hidden)).await
    }
}

#[cfg(test)]
mod tests;
