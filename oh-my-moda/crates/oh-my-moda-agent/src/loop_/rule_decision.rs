//! `loop_::permission_gate` 的權限規則判定：MCP 工具走參數級規則，其餘工具走一般規則。
//! 回傳值未含 accept-program 閘門，由呼叫端再套用 `accepted_program_gate::apply`。

use super::{file_gate, mcp_permission};
use crate::tool::file_access::FileTarget;
use crate::tool::Tool;
use oh_my_moda_config::path_rules;
use oh_my_moda_config::permission::bash_files::{self, Restriction};
use oh_my_moda_config::permission_rules::RuleDecision;
use oh_my_moda_config::settings::Settings;
use serde_json::Value;
use std::sync::Arc;

/// 依 allow／ask／deny 規則判定工具呼叫。`mapped` 為 Claude Code 工具名稱，`arg` 為主要參數，
/// `target` 為檔案工具已正規化的路徑（D-148）。
pub(super) fn evaluate(
    tool_name: &str,
    tool_args: &Value,
    settings: &Settings,
    registered: Option<&Arc<dyn Tool>>,
    mapped: &str,
    arg: Option<&str>,
    target: Option<&FileTarget>,
) -> RuleDecision {
    if tool_name == "mcp" || tool_name.starts_with("mcp__") {
        mcp_permission::mcp_rule_decision(tool_name, tool_args, settings, registered)
    } else if let Some(target) = target {
        path_rules::evaluate(&settings.permissions, mapped, &target.access(), &file_gate::roots())
    } else {
        let by_text = path_rules::evaluate_without_path(&settings.permissions, mapped, arg);
        match arg.filter(|_| tool_name == "bash") {
            Some(command) => with_files(by_text, settings, command),
            None => by_text,
        }
    }
}

/// Bash 命令中命中 `Read(路徑)`、`Edit(路徑)` 的檔案（SA-323）。
fn restricted_file(settings: &Settings, command: &str) -> Option<Restriction> {
    let (cwd, home) = file_gate::cwd_and_home();
    bash_files::restriction(&settings.permissions, command, &cwd, home.as_deref(), file_gate::roots)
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
