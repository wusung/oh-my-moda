//! `loop_::permission_gate` 的權限規則判定：MCP 工具走參數級規則，其餘工具走一般規則。
//! 回傳值未含 accept-program 閘門，由呼叫端再套用 `accepted_program_gate::apply`。

use super::{file_gate, mcp_permission, ToolPermission};
use crate::tool::file_access::FileTarget;
use crate::tool::Tool;
use oh_my_moda_config::path_rules;
use oh_my_moda_config::permission::bash_files::{self, Restriction};
use oh_my_moda_config::permission_rules::bash::{judge, Judgement, Place};
use oh_my_moda_config::permission_rules::{param, RuleDecision};
use oh_my_moda_config::settings::{PermissionMode, Settings};
use oh_my_moda_config::settings_env::command_home;
use oh_my_moda_config::shell;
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
    let base = if tool_name == "mcp" || tool_name.starts_with("mcp__") {
        mcp_permission::mcp_rule_decision(tool_name, tool_args, settings, registered)
    } else if let Some(target) = target {
        path_rules::evaluate(&settings.permissions, &mapped, &target.access(), &file_gate::roots())
    } else if let Some(command) = arg.filter(|_| tool_name == "bash") {
        with_files(judge_bash(command, settings, mode).decision, settings, command)
    } else {
        path_rules::evaluate_without_path(&settings.permissions, &mapped, arg)
    };
    // REQ-401：內建工具的參數規則在任何自動放行之前併入（MCP 的在 matcher 內比對）。
    param::restrict(base, &settings.permissions.deny, &settings.permissions.ask, &mapped, tool_args)
}

/// Bash 命令逐段判定（D-219）；寫入目標與 `cd` 以目前的工作目錄判定。
fn judge_bash(command: &str, settings: &Settings, mode: PermissionMode) -> Judgement {
    let permissions = &settings.permissions;
    let ((cwd, _), roots) = (file_gate::cwd_and_home(), file_gate::roots());
    let accept_edits = matches!(mode, PermissionMode::Accept | PermissionMode::AcceptEdits);
    let place = Place { permissions, cwd: &cwd, roots: &roots, accept_edits };
    judge(shell::current().kind(), &permissions.allow, &permissions.ask, &permissions.deny, command, Some(&place))
}

/// Bash 的拒絕與詢問訊息附上命中的那一段，或不能放行的原因（D-219）。
/// `rule` 是最後採用的判定；由檔案規則決定時不附，因為原因不同。
pub(super) fn noted(
    answer: ToolPermission,
    rule: &RuleDecision,
    tool_name: &str,
    arg: Option<&str>,
    settings: &Settings,
    mode: PermissionMode,
) -> ToolPermission {
    let judged = arg.filter(|_| tool_name == "bash").map(|command| judge_bash(command, settings, mode));
    match (answer, judged.filter(|j| j.decision == *rule).and_then(|j| j.note)) {
        (ToolPermission::Deny(msg), Some(note)) => ToolPermission::Deny(format!("{msg}（{note}）")),
        (ToolPermission::NeedsPrompt(msg, offers), Some(note)) => ToolPermission::NeedsPrompt(format!("{msg}（{note}）"), offers),
        (answer, _) => answer,
    }
}

/// Bash 命令中命中 `Read(路徑)`、`Edit(路徑)` 的檔案（SA-323）。
fn restricted_file(settings: &Settings, command: &str) -> Option<Restriction> {
    let (cwd, _) = file_gate::cwd_and_home();
    let home = command_home(); // 命令的 `HOME` 可能由設定檔指定；規則的 `~` 仍是 ommd 的（D-145）
    bash_files::restriction(&settings.permissions, shell::current().kind(), command, &cwd, home.as_deref(), file_gate::roots)
}

/// 合併 Bash 規則與檔案規則：deny ＞ ask ＞ allow；檔案規則只會加嚴。
fn with_files(by_text: RuleDecision, settings: &Settings, command: &str) -> RuleDecision {
    if matches!(by_text, RuleDecision::Deny(_)) {
        return by_text;
    }
    match restricted_file(settings, command).map(|r| r.decision) {
        Some(deny @ RuleDecision::Deny(_)) => deny,
        Some(ask) if !matches!(by_text, RuleDecision::Ask(_)) => ask,
        _ => by_text,
    }
}

/// Bash 命令因檔案規則被拒絕時，附上規則來源與第一個命中的檔案（NFR-298-05）；其他情況同 [`explained`]。
pub(super) fn explained_call(
    reason: String,
    settings: &Settings,
    rule: &RuleDecision,
    target: Option<&FileTarget>,
    command: Option<String>,
) -> String {
    let hit = command.and_then(|c| restricted_file(settings, &c)).filter(|r| r.decision == *rule);
    match hit {
        Some(r) => format!("{reason}{}（檔案：{}）", path_rules::advice::explain(rule), r.path.display()),
        None => explained(reason, rule, target),
    }
}

/// 檔案工具的拒絕訊息附上規則來源與建議寫法（NFR-298-05）。
pub(super) fn explained(reason: String, rule: &RuleDecision, target: Option<&FileTarget>) -> String {
    let extra = target.map(|_| path_rules::advice::explain(rule)).unwrap_or_default();
    format!("{reason}{extra}")
}

#[cfg(test)]
mod tests;
