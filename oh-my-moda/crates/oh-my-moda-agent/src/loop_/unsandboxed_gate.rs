//! `dangerouslyDisableSandbox` 權限閘門（SA-354 commit 2 C）。
//! 只在 `requested` 為真時介入；其餘不動，不改既有流程。

use super::tool_permission::{GateCtx, ToolPermission};
use crate::approval_prompt::dialog::Offers;
use crate::tool::sandbox::unsandboxed;
use oh_my_moda_config::permission_rules::{parse_rule_parts, RuleList};
use oh_my_moda_config::settings::Settings;
use oh_my_moda_config::tool_names;

/// `dangerouslyDisableSandbox:true` 規則的原文（以結構比對，不直接比對命令字串）。
const UNSANDBOXED_RULE: &str = "Bash(dangerouslyDisableSandbox:true)";

/// 在要求沙箱外執行時不算數的 Bash allow 規則 pattern（C.2）。
const BROAD_BASH_PATTERNS: [Option<&str>; 4] = [None, Some("*"), Some("**"), Some("dangerouslyDisableSandbox:true")];

/// 解析 `Bash(dangerouslyDisableSandbox:true)` 的結構。
fn unsandboxed_rule_parts() -> Option<(String, Option<String>)> {
    parse_rule_parts(UNSANDBOXED_RULE)
}

/// C.1 規則管制：`Bash(dangerouslyDisableSandbox:true)` 出現在 deny → 拒絕；
/// 出現在 ask → 詢問；出現在 allow → 放行。順序：任何 deny ＞ 任何 ask ＞ allow。
/// 回傳 `Some` 代表已做最終決定；`None` 代表繼續原流程。
pub(super) fn rule_pipe(ctx: &GateCtx, settings: &Settings) -> Option<ToolPermission> {
    if !unsandboxed::requested(ctx.tool_name, &ctx.tool_args) {
        return None;
    }
    let parts = unsandboxed_rule_parts()?;
    let perms = &settings.permissions;
    for list in [RuleList::Deny, RuleList::Ask, RuleList::Allow] {
        let rules = match list {
            RuleList::Deny => &perms.deny,
            RuleList::Ask => &perms.ask,
            RuleList::Allow => &perms.allow,
        };
        let hits = rules.iter().any(|r| {
            parse_rule_parts(r).is_some_and(|(tool, pattern)| {
                tool_names::matches(&tool, "bash") && pattern.as_deref() == parts.1.as_deref()
            })
        });
        if !hits {
            continue;
        }
        return match list {
            RuleList::Deny => Some(ToolPermission::Deny(format!(
                "Run outside of the sandbox: {UNSANDBOXED_RULE} is denied by a deny rule"
            ))),
            RuleList::Ask => Some(ToolPermission::NeedsPrompt(
                format!("Run outside of the sandbox: {UNSANDBOXED_RULE} requires confirmation"),
                Offers::default(),
            )),
            RuleList::Allow => Some(ToolPermission::Allow),
        };
    }
    None
}

/// C.2：判定前從 allow 移除寬鬆的 Bash 規則（Bash、Bash(*)、Bash(**)、
/// Bash(dangerouslyDisableSandbox:true)）。只在 `requested` 為真時有變更。
pub(super) fn narrow_settings(settings: &Settings, requested: bool) -> Option<Settings> {
    if !requested {
        return None;
    }
    let mut copy = settings.clone();
    let before = copy.permissions.allow.len();
    copy.permissions.allow.retain(|rule| {
        let Some((tool, pattern)) = parse_rule_parts(rule) else { return true };
        if !tool_names::matches(&tool, "bash") {
            return true;
        }
        !BROAD_BASH_PATTERNS.contains(&pattern.as_deref())
    });
    if copy.permissions.allow.len() == before {
        None
    } else {
        Some(copy)
    }
}
