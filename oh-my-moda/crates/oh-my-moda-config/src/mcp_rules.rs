//! SA-305／REQ-287 FR-287-09：個別 MCP 工具 `mcp__<server>__<tool>` 的權限規則比對，
//! 對標 Claude Code（https://code.claude.com/docs/en/permissions）：
//!
//! - `mcp__<server>`、`mcp__<server>__*`：該 server 全部工具；`mcp__<server>__<tool>`：單一工具。
//! - deny／ask 的工具名位置可用任意 glob（`mcp__*` 涵蓋所有 MCP 工具）；裸名 `mcp__reports`、
//!   `mcp__reports__v2` 也涵蓋名稱以 `reports__` 開頭的 server（如 `reports__v2`）。
//! - allow 的 glob 必須以字面 `mcp__<server>__` 開頭，`*`、`mcp__*` 等未錨定的 allow glob 不放行；
//!   allow 的裸名 `mcp__<x>` 只認名稱恰為 `<x>` 的 server。
//! - allow 規則帶 specifier（括號）時不匹配任何呼叫；deny／ask 的 `(<param>:<pattern>)`
//!   沿用 REQ-266／SA-272 的參數級語意。
//!
//! `server`／`tool` 一律是正規化後的名稱（與送給模型的工具名一致）；比對不分大小寫，
//! 與 [`crate::permission_rules::rule_matches`] 相同。

use crate::permission_rules::{check_rule, glob_match, parse_rule_parts, pattern_matches, RuleDecision};
use serde_json::Value;

/// 規則所在的清單：allow 與 deny／ask 的工具名比對規則不同。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum List {
    Allow,
    AskOrDeny,
}

/// 工具全名 `mcp__<server>__<tool>`。
pub fn full_name(server: &str, tool: &str) -> String {
    format!("mcp__{server}__{tool}")
}

/// 規則的工具名部分（括號前）是否涵蓋 `server` 的 `tool`。
fn name_matches(rule_tool: &str, server: &str, tool: &str, list: List) -> bool {
    let rule = rule_tool.to_ascii_lowercase();
    let server = server.to_ascii_lowercase();
    let full = full_name(&server, &tool.to_ascii_lowercase());
    let Some(rest) = rule.strip_prefix("mcp__") else {
        return false;
    };
    if rule.contains('*') {
        return match list {
            List::AskOrDeny => glob_match(&rule, &full),
            List::Allow => {
                let anchor = format!("mcp__{server}__");
                rule.starts_with(&anchor) && glob_match(&rule, &full)
            }
        };
    }
    if rule == full {
        return true;
    }
    match list {
        List::Allow => !rest.contains("__") && rest == server,
        List::AskOrDeny => server == rest || server.starts_with(&format!("{rest}__")),
    }
}

/// 單一規則是否命中這次 MCP 工具呼叫。無法解析的規則一律不命中。
fn rule_hits(rule: &str, server: &str, tool: &str, args: &Value, list: List) -> bool {
    if check_rule(rule).is_err() {
        return false;
    }
    let Some((rule_tool, pattern)) = parse_rule_parts(rule) else {
        return false;
    };
    if !name_matches(&rule_tool, server, tool, list) {
        return false;
    }
    match (list, pattern.as_deref()) {
        (_, None) => true,
        (List::Allow, Some(_)) => false,
        (List::AskOrDeny, Some("*" | "**")) => true,
        (List::AskOrDeny, Some(p)) => match p.split_once(':') {
            Some((param, sub)) => args
                .get(param.trim())
                .and_then(Value::as_str)
                .is_some_and(|s| pattern_matches(sub.trim(), s)),
            None => false,
        },
    }
}

fn first_hit(rules: &[String], server: &str, tool: &str, args: &Value, list: List) -> Option<String> {
    rules.iter().find(|r| rule_hits(r, server, tool, args, list)).cloned()
}

/// 依 deny > ask > allow 評估一次 MCP 工具呼叫。
pub fn evaluate(
    allow: &[String],
    ask: &[String],
    deny: &[String],
    server: &str,
    tool: &str,
    args: &Value,
) -> RuleDecision {
    first_hit(deny, server, tool, args, List::AskOrDeny)
        .map(RuleDecision::Deny)
        .or_else(|| first_hit(ask, server, tool, args, List::AskOrDeny).map(RuleDecision::Ask))
        .or_else(|| first_hit(allow, server, tool, args, List::Allow).map(RuleDecision::Allow))
        .unwrap_or(RuleDecision::Unmatched)
}

/// 不帶 specifier 的 deny 規則涵蓋此工具時回傳該規則：工具不送給模型（從 context 移除）。
pub fn hidden_by_deny(deny: &[String], server: &str, tool: &str) -> Option<String> {
    deny.iter()
        .find(|r| !crate::tool_rules::rule_tool(r).1 && rule_hits(r, server, tool, &Value::Null, List::AskOrDeny))
        .cloned()
}

#[cfg(test)]
mod tests;
