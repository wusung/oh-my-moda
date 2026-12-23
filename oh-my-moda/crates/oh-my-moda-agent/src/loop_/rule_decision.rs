//! `loop_::permission_gate` 的權限規則判定：MCP 工具走參數級規則，其餘工具走一般規則。
//! 回傳值未含 accept-program 閘門，由呼叫端再套用 `accepted_program_gate::apply`。

use super::{file_gate, mcp_permission, ToolPermission};
use crate::tool::file_access::FileTarget;
use crate::tool::Tool;
use oh_my_moda_config::path_rules;
use oh_my_moda_config::permission_rules::bash::{judge, Judgement, Place};
use oh_my_moda_config::permission_rules::RuleDecision;
use oh_my_moda_config::settings::{PermissionMode, Settings};
use serde_json::Value;
use std::sync::Arc;

/// 依 allow／ask／deny 規則判定工具呼叫。`arg` 為主要參數，`target` 為檔案工具已正規化的路徑（D-148），
/// `mode` 決定 Bash 寫入工作目錄內的檔案是否需要規則（D-219）。
pub(super) fn evaluate(
    tool_name: &str,
    tool_args: &Value,
    settings: &Settings,
    registered: Option<&Arc<dyn Tool>>,
    mode: PermissionMode,
    arg: Option<&str>,
    target: Option<&FileTarget>,
) -> RuleDecision {
    let mapped = oh_my_moda_hooks::claude_tool_name(tool_name);
    if tool_name == "mcp" || tool_name.starts_with("mcp__") {
        mcp_permission::mcp_rule_decision(tool_name, tool_args, settings, registered)
    } else if let Some(target) = target {
        path_rules::evaluate(&settings.permissions, &mapped, &target.access(), &file_gate::roots())
    } else if let Some(command) = arg.filter(|_| tool_name == "bash") {
        judge_bash(command, settings, mode).decision
    } else {
        path_rules::evaluate_without_path(&settings.permissions, &mapped, arg)
    }
}

/// Bash 命令逐段判定（D-219）；寫入目標與 `cd` 以目前的工作目錄判定。
fn judge_bash(command: &str, settings: &Settings, mode: PermissionMode) -> Judgement {
    let permissions = &settings.permissions;
    let (cwd, roots) = (std::env::current_dir().unwrap_or_else(|_| ".".into()), file_gate::roots());
    let accept_edits = matches!(mode, PermissionMode::Accept | PermissionMode::AcceptEdits);
    let place = Place { permissions, cwd: &cwd, roots: &roots, accept_edits };
    judge(&permissions.allow, &permissions.ask, &permissions.deny, command, Some(&place))
}

/// Bash 的拒絕與詢問訊息附上命中的那一段，或不能放行的原因（D-219）。
pub(super) fn noted(answer: ToolPermission, tool_name: &str, arg: Option<&str>, settings: &Settings, mode: PermissionMode) -> ToolPermission {
    let note = arg.filter(|_| tool_name == "bash").and_then(|command| judge_bash(command, settings, mode).note);
    match (answer, note) {
        (ToolPermission::Deny(msg), Some(note)) => ToolPermission::Deny(format!("{msg}（{note}）")),
        (ToolPermission::NeedsPrompt(msg), Some(note)) => ToolPermission::NeedsPrompt(format!("{msg}（{note}）")),
        (answer, _) => answer,
    }
}

/// 檔案工具的拒絕訊息附上規則來源與建議寫法（NFR-298-05）。
pub(super) fn explained(reason: String, rule: &RuleDecision, target: Option<&FileTarget>) -> String {
    let extra = target.map(|_| path_rules::advice::explain(rule)).unwrap_or_default();
    format!("{reason}{extra}")
}
