//! REQ-013：工具允許／拒絕清單（`--allowed-tools`／`--disallowed-tools`，settings
//! `allowedTools`／`disallowedTools`）。
//!
//! 對標 Claude Code：清單項目即權限規則（`Bash`、`Edit`、`Bash(git *)`），
//! 併入 `permissions.allow`／`permissions.deny`，由既有權限閘門在工具執行前套用
//! （deny > ask > allow）。裸工具名的 deny（如 `Bash`）另將該工具自模型可用工具移除。
//! 無效項目（未知工具、語法錯誤）不套用，回傳警告字串，程式繼續執行（FR-013-06）。

use crate::path_rules::{advice, is_read_rule, RuleSources};
use crate::permission_rules::{bash::compound_allow_note, check_rule_in, mcp_fully_denied, RuleList};
use crate::settings::Settings;
use crate::tool_names;

/// 依逗號或空白切分工具清單；括號內的空白與逗號不切（`"Bash(git *) Edit"` → 兩項）。
pub fn split_tool_list(s: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut depth = 0usize;
    for c in s.chars() {
        match c {
            '(' => {
                depth += 1;
                cur.push(c);
            }
            ')' => {
                depth = depth.saturating_sub(1);
                cur.push(c);
            }
            c if depth == 0 && (c == ',' || c.is_whitespace()) => {
                if !cur.trim().is_empty() {
                    out.push(cur.trim().to_string());
                }
                cur.clear();
            }
            c => cur.push(c),
        }
    }
    if !cur.trim().is_empty() {
        out.push(cur.trim().to_string());
    }
    out
}

/// 讀 settings 頂層鍵（第一個存在者）：字串依 [`split_tool_list`] 切分；字串陣列逐項保留。
/// 其他型別視為未設定。
pub fn list_from_keys(obj: &serde_json::Map<String, serde_json::Value>, keys: &[&str]) -> Option<Vec<String>> {
    let v = keys.iter().find_map(|k| obj.get(*k))?;
    match v {
        serde_json::Value::String(s) => Some(split_tool_list(s)),
        serde_json::Value::Array(a) => Some(
            a.iter().filter_map(|x| x.as_str()).map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).collect(),
        ),
        _ => None,
    }
}

/// 規則的工具名（括號前）與是否帶 pattern。
pub fn rule_tool(rule: &str) -> (&str, bool) {
    match rule.find('(') {
        Some(i) => (rule[..i].trim(), true),
        None => (rule.trim(), false),
    }
}

/// 驗證並併入單一清單；回傳（有效項目, 警告）。
fn merge_list(flag: &str, list: RuleList, items: &[String], sources: &RuleSources, target: &mut Vec<String>) -> (Vec<String>, Vec<String>) {
    let mut valid = Vec::new();
    let mut warnings = Vec::new();
    for raw in items.iter().flat_map(|s| split_tool_list(s)) {
        match check_rule_in(&raw, list) {
            Ok(()) => {
                let suspect = || sources.suspect_start(list, &raw).map(|start| advice::suspect_note(&raw, list, &start));
                if let Some(note) = advice::text_only_note(&raw, list).or_else(suspect).or_else(|| compound_allow_note(&raw, list)) {
                    warnings.push(format!("ommd: warning: {flag}: '{raw}' {note}"));
                }
                if !target.iter().any(|r| r == &raw) {
                    target.push(raw.clone());
                }
                if !valid.contains(&raw) {
                    valid.push(raw);
                }
            }
            Err(e) => warnings.push(format!("ommd: warning: {flag}: ignoring '{raw}': {e}")),
        }
    }
    (valid, warnings)
}

/// 將 settings 檔的 `allowedTools`／`disallowedTools` 與 CLI 旗標合併為權限規則。
/// 結果寫回 `settings.allowed_tools`／`settings.disallowed_tools`（僅有效項目，供顯示），
/// 並附加到 `settings.permissions.allow`／`deny`。回傳無效項目警告（呼叫端印到 stderr）。
pub fn apply_tool_rules(settings: &mut Settings, cli_allowed: &[String], cli_disallowed: &[String]) -> Vec<String> {
    let allowed: Vec<String> = settings.allowed_tools.clone().unwrap_or_default().into_iter().chain(cli_allowed.iter().cloned()).collect();
    let disallowed: Vec<String> = settings.disallowed_tools.clone().unwrap_or_default().into_iter().chain(cli_disallowed.iter().cloned()).collect();
    let permissions = &mut settings.permissions;
    permissions.sources.add_command_line(cli_allowed, cli_disallowed);
    let (a, mut warnings) = merge_list("--allowed-tools", RuleList::Allow, &allowed, &permissions.sources, &mut permissions.allow);
    let (d, w) = merge_list("--disallowed-tools", RuleList::Deny, &disallowed, &permissions.sources, &mut permissions.deny);
    warnings.extend(w);
    settings.permissions.unclear_read_rule |= disallowed.iter().any(|r| is_read_rule(r) && check_rule_in(r, RuleList::Deny).is_err());
    settings.allowed_tools = if allowed.is_empty() { None } else { Some(a) };
    settings.disallowed_tools = if disallowed.is_empty() { None } else { Some(d) };
    warnings
}

/// 工具是否被裸名 deny（`Bash` 而非 `Bash(git *)`）整個移除；`internal` 是登記的名稱。
/// MCP 工具另支援 server 與 glob 規則（FR-287-09）。
pub fn builtin_fully_denied(settings: &Settings, internal: &str) -> bool {
    settings.permissions.deny.iter().any(|r| {
        let (tool, has_pattern) = rule_tool(r);
        (!has_pattern && tool_names::bare_deny_covers(tool, internal)) || mcp_fully_denied(r, internal)
    })
}

/// 允許清單中出現的工具名（[`tool_names::canonical`] 的形式，去重；含帶 pattern 的規則）。
pub fn allowed_tool_names(settings: &Settings) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for r in settings.allowed_tools.iter().flatten() {
        let name = tool_names::canonical(rule_tool(r).0);
        if !out.contains(&name) {
            out.push(name);
        }
    }
    out
}

/// `/permissions` 顯示用：目前生效的允許／拒絕工具清單（FR-013-05）。
pub fn render_tool_rules(settings: &Settings) -> String {
    let fmt = |v: &Option<Vec<String>>| match v {
        Some(list) if !list.is_empty() => list.join(", "),
        _ => "（未設定）".to_string(),
    };
    format!(
        "工具允許清單（--allowed-tools／allowedTools）：{}\n工具拒絕清單（--disallowed-tools／disallowedTools）：{}\n",
        fmt(&settings.allowed_tools),
        fmt(&settings.disallowed_tools)
    )
}

#[cfg(test)]
mod tests;
