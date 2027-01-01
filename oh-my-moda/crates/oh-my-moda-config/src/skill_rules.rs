//! `Skill`／`Skill(名稱)`／`Skill(名稱 *)` 權限規則比對（REQ-291 FR-291-14）。
//!
//! 對標 Claude Code：`Skill(名稱)` 只看技能名稱、不看參數；deny／ask 規則寫任何一個可呼叫到
//! 該技能的名稱都生效（避免換個寫法繞過），allow 規則只認技能本名與本次呼叫所用的名稱。

use crate::permission_rules::{check_rule, glob_match, is_open_allow, param, pattern_matches, RuleDecision, RuleList};
use crate::settings::PermissionsSettings;
use crate::tool_names;
use crate::tool_rules::rule_tool;
use serde_json::Value;

/// 一次 `Skill` 呼叫中供規則比對的資訊。
pub struct SkillRuleTarget<'a> {
    /// 技能本名（外掛技能含前綴）。
    pub name: &'a str,
    /// 模型本次使用的名稱（已去除開頭的 `/`）。
    pub invoked: &'a str,
    /// 同一技能的其他名稱：frontmatter `name`、省略外掛前綴的名稱。
    pub other_names: &'a [String],
    pub args: &'a str,
}

/// 依 deny > ask > allow 評估。
pub fn evaluate(permissions: &PermissionsSettings, target: &SkillRuleTarget) -> RuleDecision {
    let own = [target.name, target.invoked];
    let all: Vec<&str> = own.into_iter().chain(target.other_names.iter().map(String::as_str)).collect();
    let find = |rules: &[String], names: &[&str]| {
        rules.iter().find(|r| names.iter().any(|n| rule_matches(r, n, target.args))).cloned()
    };
    if let Some(r) = find(&permissions.deny, &all) {
        return RuleDecision::Deny(r);
    }
    if let Some(r) = find(&permissions.ask, &all) {
        return RuleDecision::Ask(r);
    }
    let allow: Vec<_> = permissions.allow.iter().filter(|r| !is_open_allow(r, RuleList::Allow)).cloned().collect();
    find(&allow, &own).map_or(RuleDecision::Unmatched, RuleDecision::Allow)
}

/// [`evaluate`] 再併入參數規則（REQ-401）：`input` 是模型送出的原始輸入。須用在自動放行之前。
pub fn evaluate_input(permissions: &PermissionsSettings, target: &SkillRuleTarget, input: &Value) -> RuleDecision {
    param::restrict(evaluate(permissions, target), &permissions.deny, &permissions.ask, "skill", input)
}

fn rule_matches(rule: &str, name: &str, args: &str) -> bool {
    let rule = rule.trim();
    let (tool, has_pattern) = rule_tool(rule);
    if !tool_names::matches(tool, "skill") || check_rule(rule).is_err() {
        return false;
    }
    if !has_pattern {
        return true;
    }
    let pattern = rule[tool.len()..].trim().trim_start_matches('(').trim_end_matches(')').trim();
    let pattern = pattern.strip_prefix('/').unwrap_or(pattern);
    // `Skill(外掛:*)` 的 `:*` 是名稱前綴，不只是「名稱＋任意參數」，故另以原樣 glob 比對。
    pattern_matches(pattern, name)
        || glob_match(pattern, name)
        || (!args.is_empty() && pattern_matches(pattern, &format!("{name} {args}")))
}

#[cfg(test)]
mod tests;
