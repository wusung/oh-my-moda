//! MCP permission rules (REQ-266 parameter level, REQ-287 FR-287-09 names).
//!
//! Rules are compared with the normalized full tool name. Deny and ask rules
//! err on the side of matching: names written with the original characters
//! are normalized, globs may appear anywhere, and a bare server name also
//! covers servers that share it as a `__`-separated prefix. Allow rules match
//! only names anchored to the actual server and never with a specifier.

use super::{check_rule, glob_match, parse_rule_parts, pattern_matches, RuleDecision};
use crate::mcp_names::{full_name, is_name_char, normalize};
use crate::tool_names::canonical;
use serde_json::Value;

/// The resource tools that, with the individual tools, replaced the generic `mcp` tool.
const RESOURCE_TOOLS: [&str; 2] = ["listmcpresourcestool", "readmcpresourcetool"];

pub fn mcp_full_tool_name(server: &str, tool: &str) -> String {
    full_name(server, tool)
}

/// 從 `mcp` 工具參數擷取 (server, tool, tool_args)；僅 call_tool 且欄位齊全時回傳 Some。
pub fn mcp_call_info(args: &Value) -> Option<(&str, &str, &Value)> {
    if args.get("operation").and_then(Value::as_str) != Some("call_tool") {
        return None;
    }
    let server = args.get("server_name").and_then(Value::as_str)?;
    let tool = args.get("tool_name").and_then(Value::as_str)?;
    let tool_args = args.get("tool_args")?;
    Some((server, tool, tool_args))
}

/// Whether `name` (starting with `mcp__`) can be the tool part of a rule:
/// `mcp__<server>`, `mcp__<server>__<tool>` or a glob such as `mcp__*`.
pub(super) fn is_rule_name(name: &str) -> bool {
    name.strip_prefix("mcp__").is_some_and(|rest| !rest.is_empty() && !rest.starts_with("__") && !rest.ends_with("__"))
}

/// Rule tool name in comparable form: normalized (globs kept), lower case.
fn comparable(name: &str) -> String {
    let normalized: String = name.chars().map(|c| if c == '*' || is_name_char(c) { c } else { '_' }).collect();
    normalized.to_ascii_lowercase()
}

/// Whether a rule names the former generic `mcp` tool.
fn is_generic(rule_tool: &str) -> bool {
    canonical(rule_tool) == "mcp"
}

/// Whether a deny／ask rule's tool part covers the full tool name.
fn covers(rule_tool: &str, full_name: &str) -> bool {
    let rule = comparable(rule_tool);
    let name = full_name.to_ascii_lowercase();
    if is_generic(rule_tool) {
        // Name of the former generic tool, through which every server was reached.
        return name.starts_with("mcp__") || RESOURCE_TOOLS.contains(&name.as_str());
    }
    if !rule.starts_with("mcp__") {
        // `*` covers every tool, `*__echo` this tool of any server (D-144).
        return rule.contains('*') && glob_match(&rule, &name);
    }
    glob_match(&rule, &name) || (!rule.contains('*') && name.strip_prefix(&rule).is_some_and(|r| r.starts_with("__")))
}

/// Whether a bare deny rule removes the tool `full_name` from the model's tools.
pub fn mcp_fully_denied(rule: &str, full_name: &str) -> bool {
    // A tool name may itself contain parentheses: compare the whole rule first.
    if rule.starts_with("mcp__") && normalize(rule).eq_ignore_ascii_case(full_name) {
        return true;
    }
    match parse_rule_parts(rule) {
        Some((tool, pattern)) => matches!(pattern.as_deref(), None | Some("*") | Some("**")) && covers(&tool, full_name),
        None => false,
    }
}

/// 判斷單一 deny／ask 規則是否命中 MCP 呼叫（整層或參數級 `param:pattern`）。
pub fn mcp_rule_matches(rule: &str, server: &str, tool: &str, tool_args: &Value) -> bool {
    let full = full_name(server, tool);
    if mcp_fully_denied(rule, &full) {
        return true;
    }
    if check_rule(rule).is_err() {
        return false;
    }
    let Some((rule_tool, Some(pattern))) = parse_rule_parts(rule) else {
        return false;
    };
    let Some((param, sub)) = pattern.split_once(':') else {
        return false; // 非參數級模式，MCP 無主參數可比對
    };
    // 參數規則只用於單一工具；server 整體與萬用字元寫法略過（REQ-401 FR-401-06）。
    let applies = if is_generic(&rule_tool) {
        covers(&rule_tool, &full)
    } else {
        comparable(&rule_tool) == full.to_ascii_lowercase()
    };
    let (param, sub) = (param.trim().to_lowercase(), sub.trim().to_lowercase());
    applies
        && tool_args.as_object().is_some_and(|args| {
            args.iter().any(|(name, value)| name.to_lowercase() == param && value_hits(&sub, value))
        })
}

/// MCP 參數值是否命中（FR-401-05）：不分大小寫，陣列任一元素相符即可；
/// 物件、null 與巢狀陣列判定不出值，視為命中。`pattern` 須已轉小寫。
fn value_hits(pattern: &str, value: &Value) -> bool {
    let scalar = |text: &str| {
        let text = text.to_lowercase();
        // `pattern_matches` 保留舊有的 `:*`、` *` 寫法。
        glob_match(pattern, &text) || pattern_matches(pattern, &text)
    };
    let element = |item: &Value| match item {
        Value::String(text) => scalar(text),
        Value::Bool(_) | Value::Number(_) => scalar(&item.to_string()),
        Value::Null | Value::Array(_) | Value::Object(_) => true,
    };
    match value {
        Value::Array(items) => items.iter().any(element),
        _ => element(value),
    }
}

/// Why an allow rule for MCP tools can never approve a call; `None` when it
/// can (or is not an MCP rule).
pub fn mcp_allow_rule_problem(rule: &str) -> Option<String> {
    let (tool, pattern) = parse_rule_parts(rule)?;
    if is_generic(&tool) {
        return Some("通用 mcp 工具已移除；請改用 mcp__<server>__*".to_string());
    }
    let rest = tool.strip_prefix("mcp__")?;
    if pattern.is_some() {
        return Some("MCP 工具的 allow 規則不可帶括號；請改用 mcp__<server>__<tool>".to_string());
    }
    if comparable(&tool) != tool.to_ascii_lowercase() {
        return Some(format!("名稱含 A-Z a-z 0-9 _ - 以外的字元；請改寫為 {}", normalize(&tool)));
    }
    let star = rest.find('*')?;
    let anchored = rest[..star].find("__").is_some_and(|i| i > 0);
    (!anchored).then(|| "allow 規則的 '*' 之前必須是完整的 mcp__<server>__".to_string())
}

/// Whether an allow rule approves calls of `tool` on `server`.
fn allow_matches(rule: &str, server: &str, tool: &str) -> bool {
    if check_rule(rule).is_err() || mcp_allow_rule_problem(rule).is_some() {
        return false;
    }
    let rule = rule.trim().to_ascii_lowercase();
    let full = full_name(server, tool).to_ascii_lowercase();
    let server = normalize(server).to_ascii_lowercase();
    if rule.contains('*') {
        return rule.starts_with(&format!("mcp__{server}__")) && glob_match(&rule, &full);
    }
    // `mcp__a__b` reads as tool `b` of server `a`, never as a server named `a__b`.
    let plain_server = !server.contains("__") && !server.ends_with('_');
    rule == full || (plain_server && rule == format!("mcp__{server}"))
}

/// 找出第一條命中的 deny／ask MCP 規則（原文）。
pub fn first_matching_mcp_rule(rules: &[String], server: &str, tool: &str, tool_args: &Value) -> Option<String> {
    rules.iter().find(|r| mcp_rule_matches(r, server, tool, tool_args)).cloned()
}

/// 依 deny > ask > allow 優先序評估 MCP 規則（FR-266-01～03、FR-287-09）。
pub fn evaluate_mcp_rules(
    allow: &[String],
    ask: &[String],
    deny: &[String],
    server: &str,
    tool: &str,
    tool_args: &Value,
) -> RuleDecision {
    if let Some(r) = first_matching_mcp_rule(deny, server, tool, tool_args) {
        return RuleDecision::Deny(r);
    }
    if let Some(r) = first_matching_mcp_rule(ask, server, tool, tool_args) {
        return RuleDecision::Ask(r);
    }
    match allow.iter().find(|r| allow_matches(r, server, tool)) {
        Some(r) => RuleDecision::Allow(r.clone()),
        None => RuleDecision::Unmatched,
    }
}

/// 從 `mcp` 工具呼叫參數評估參數級/整層工具 deny/ask/allow 規則。
/// 非 call_tool 或欄位缺失時回傳 `Unmatched`（交由一般規則路徑）。
pub fn evaluate_mcp_for_tool_args(allow: &[String], ask: &[String], deny: &[String], tool_args: &Value) -> RuleDecision {
    let Some((server, tool, mcp_args)) = mcp_call_info(tool_args) else {
        return RuleDecision::Unmatched;
    };
    evaluate_mcp_rules(allow, ask, deny, server, tool, mcp_args)
}

#[cfg(test)]
mod tests;
