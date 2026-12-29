//! 要求在沙箱外執行（`dangerouslyDisableSandbox: true`）的 Bash 呼叫的權限規則（SA-354，REQ-073 FR-073-20）。
//! 只調整規則與分類，最後仍由一般流程依權限模式決定。

use super::ToolPermission;
use oh_my_moda_config::permission::ToolClass;
use oh_my_moda_config::permission_rules::{parse_rule_parts, RuleDecision};
use oh_my_moda_config::settings::Settings;
use oh_my_moda_config::tool_names;

/// 管制這個參數的規則內容：`Bash(dangerouslyDisableSandbox:true)`。只有寫在 deny、ask 才有作用。
const PARAM_RULE: &str = "dangerouslyDisableSandbox:true";

/// Bash 規則的內容（沒有括號為 `Some(None)`）；其他工具的規則為 `None`。
fn bash_content(rule: &str) -> Option<Option<String>> {
    let (tool, content) = parse_rule_parts(rule)?;
    tool_names::matches(&tool, "bash").then_some(content)
}

/// 去掉不足以免詢問的 allow 規則：不帶內容的 Bash 規則，以及管制參數的規則。沒有這種規則時回 `None`。
pub(super) fn without_broad_rules(settings: &Settings) -> Option<Settings> {
    let counts = |rule: &String| match bash_content(rule) {
        None => true,
        Some(content) => !matches!(content.as_deref().map(str::trim), None | Some("" | "*" | "**" | PARAM_RULE)),
    };
    if settings.permissions.allow.iter().all(counts) {
        return None;
    }
    let mut copy = settings.clone();
    copy.permissions.allow.retain(counts);
    Some(copy)
}

/// 併入管制參數的規則。任何 deny 優先於 ask，ask 優先於 allow。
pub(super) fn restrict(rule: RuleDecision, settings: &Settings) -> RuleDecision {
    let find = |rules: &[String]| rules.iter().find(|r| bash_content(r).flatten().as_deref() == Some(PARAM_RULE)).cloned();
    if matches!(rule, RuleDecision::Deny(_)) {
        return rule;
    }
    if let Some(deny) = find(&settings.permissions.deny) {
        return RuleDecision::Deny(deny);
    }
    match (find(&settings.permissions.ask), rule) {
        (Some(ask), RuleDecision::Allow(_) | RuleDecision::Unmatched) => RuleDecision::Ask(ask),
        (_, rule) => rule,
    }
}

/// 唯讀命令與工作目錄內的檔案指令在沙箱外執行時不再免詢問。
pub(super) fn class(class: ToolClass) -> ToolClass {
    match class {
        ToolClass::ReadOnlyCommand | ToolClass::FsCommandInCwd => ToolClass::Other,
        other => other,
    }
}

/// 拒絕與詢問的原因開頭說明這是沙箱外執行。
pub(super) fn labelled(permission: ToolPermission) -> ToolPermission {
    let label = |reason: String| format!("Run outside of the sandbox: {reason}");
    match permission {
        ToolPermission::Deny(reason) => ToolPermission::Deny(label(reason)),
        ToolPermission::NeedsPrompt(reason, offers) => ToolPermission::NeedsPrompt(label(reason), offers),
        other => other,
    }
}

#[cfg(all(test, unix))]
mod tests;
