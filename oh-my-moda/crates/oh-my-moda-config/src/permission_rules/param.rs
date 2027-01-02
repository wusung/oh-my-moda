//! 依工具輸入參數比對的 deny／ask 規則 `Tool(param:value)`（REQ-401）。
//!
//! 只讓結果更嚴格：allow 規則不進這裡；`單字:*` 的舊前綴寫法保留原意，與參數比對取聯集。
//! MCP 工具的參數比對在 [`super::mcp`]，這裡只負責拒收它的無效寫法。

use serde_json::Value;

use super::{check_rule, glob_match, parse_rule_parts, web_fetch, RuleDecision};
use crate::tool_names::{self, canonical};

/// 各工具可用參數規則比對的欄位（工具名稱為 [`canonical`] 的形式，不含主要內容欄位）。
const FIELDS: &[(&str, &[&str])] = &[
    ("agent", &["description", "prompt", "subagent_type", "model", "effort", "isolation"]),
    ("askuserquestion", &["questions", "answers", "annotations", "metadata"]),
    ("bash", &["run_in_background", "timeout", "dangerouslyDisableSandbox"]),
    ("createsubagent", &["agent_type", "isolation"]),
    ("edit", &["old_string", "new_string", "replace_all"]),
    ("enterworktree", &["name"]),
    ("exitplanmode", &["plan"]),
    ("exitworktree", &["action", "discard_changes"]),
    ("getsubagent", &["subagent_id"]),
    ("glob", &["pattern"]),
    ("grep", &["pattern"]),
    ("listmcpresources", &["server"]),
    ("mcpevents", &["server", "event", "arguments", "description", "timeout_ms"]),
    ("memory", &["conversation"]),
    ("notebookedit", &["cell_id", "new_source", "cell_type", "edit_mode"]),
    ("read", &["offset", "limit"]),
    ("readmcpresource", &["server", "uri"]),
    ("sendmessage", &["subagent_id", "message"]),
    ("skill", &["skill", "args"]),
    ("taskcreate", &["subject", "description", "activeForm"]),
    ("taskget", &["taskId"]),
    ("taskstop", &["task_id"]),
    ("taskupdate", &["taskId", "id", "status", "subject", "description", "activeForm", "active_form"]),
    ("terminatesubagent", &["subagent_id"]),
    ("todowrite", &["operation", "content", "id", "status"]),
    ("write", &["content"]),
];

/// 主要內容欄位：有自己的規則語法，寫成參數規則時忽略並警告（FR-401-04）。
const PRIMARY: &[(&str, &[&str])] = &[
    ("bash", &["command"]),
    ("edit", &["path", "file_path"]),
    ("enterworktree", &["path"]),
    ("glob", &["path"]),
    ("grep", &["path"]),
    ("notebookedit", &["notebook_path"]),
    ("read", &["path", "file_path"]),
    ("webfetch", &["url"]),
    ("write", &["path", "file_path"]),
];

/// 規則內容依工具欄位的解讀。
enum Content<'a> {
    Field(&'a str, &'a str),
    Primary(&'a str, &'a str),
    /// 冒號前不是該工具的欄位：舊語法。
    Other,
}

fn listed(table: &[(&str, &[&str])], tool: &str, name: &str) -> bool {
    let tool = canonical(tool);
    table.iter().any(|(t, names)| *t == tool && names.contains(&name))
}

fn classify<'a>(tool: &str, content: &'a str) -> Content<'a> {
    let Some((name, value)) = content.split_once(':') else { return Content::Other };
    let (name, value) = (name.trim(), value.trim());
    if listed(FIELDS, tool, name) {
        Content::Field(name, value)
    } else if listed(PRIMARY, tool, name) {
        Content::Primary(name, value)
    } else {
        Content::Other
    }
}

/// 工具輸入的這個欄位是否列在欄位表或主要內容欄位表（供核對各工具的 `input_schema`）。
pub fn knows_field(tool: &str, field: &str) -> bool {
    listed(FIELDS, tool, field) || listed(PRIMARY, tool, field)
}

/// 這條規則是否比對工具參數（含單一 MCP 工具的參數規則）；
/// agent 定義的 `disallowedTools` 只有這類項目併入 `deny`。
pub fn is_param_rule(rule: &str) -> bool {
    let Some((tool, Some(content))) = parse_rule_parts(rule) else { return false };
    if tool.starts_with("mcp__") {
        return content.contains(':') && validate(rule).is_none();
    }
    matches!(classify(&tool, &content), Content::Field(..))
}

/// deny、ask 的這個內容是否不再依舊語法比對（命令樣式、路徑）。`欄位:*` 保留舊的前綴語意。
pub(crate) fn replaces_content(tool: &str, content: &str) -> bool {
    matches!(classify(tool, content), Content::Field(_, v) | Content::Primary(_, v) if v != "*")
}

/// deny、ask 規則作為參數規則的判定；`None` 表示不是參數規則，照舊語法檢查。
pub(super) fn validate(rule: &str) -> Option<Result<(), String>> {
    let (tool, content) = parse_rule_parts(rule)?;
    let content = content.filter(|c| c != "*" && c != "**")?;
    if let Some(rest) = tool.strip_prefix("mcp__") {
        let one_tool = !tool.contains('*') && rest.contains("__");
        return (content.contains(':') && !one_tool).then(|| {
            Err("MCP 參數規則只能用於單一工具 mcp__<server>__<tool>；server 整體或萬用字元寫法會被略過".to_string())
        });
    }
    match classify(&tool, &content) {
        Content::Field(..) => Some(Ok(())),
        Content::Primary(name, value) if value != "*" => Some(Err(format!(
            "'{name}' 是 {tool} 的主要內容欄位，不能寫成參數規則；請改用 {}",
            suggestion(&tool, value)
        ))),
        _ => None,
    }
}

fn suggestion(tool: &str, value: &str) -> String {
    match canonical(tool).as_str() {
        "bash" => format!("Bash({value})"),
        "webfetch" => format!("WebFetch(domain:{})", web_fetch::host_of(value).unwrap_or_else(|| "example.com".to_string())),
        "write" | "edit" | "notebookedit" => format!("Edit({value})"),
        "enterworktree" => "EnterWorktree".to_string(),
        _ => format!("Read({value})"),
    }
}

/// 內建工具的參數規則是否命中這次呼叫的輸入。
/// 沒送該欄位或為 null 不命中；陣列與物件判定不出值，視為命中（NFR-401-01）。
fn matches_input(rule: &str, tool: &str, input: &Value) -> bool {
    let Some((rule_tool, Some(content))) = parse_rule_parts(rule) else { return false };
    if rule_tool.starts_with("mcp__") || rule_tool.contains('*') || !tool_names::matches(&rule_tool, tool) {
        return false;
    }
    let Content::Field(name, pattern) = classify(&rule_tool, &content) else { return false };
    if check_rule(rule).is_err() {
        return false;
    }
    match input.get(name) {
        None | Some(Value::Null) => false,
        Some(Value::String(text)) => glob_match(pattern, text),
        Some(value @ (Value::Bool(_) | Value::Number(_))) => glob_match(pattern, &value.to_string()),
        Some(Value::Array(_) | Value::Object(_)) => true,
    }
}

/// 在其他規則的判定 `base` 上併入參數規則：參數 deny ＞ 原 deny ＞ 原 ask／參數 ask ＞ 原 allow／未命中。
pub fn restrict(base: RuleDecision, deny: &[String], ask: &[String], tool: &str, input: &Value) -> RuleDecision {
    let find = |rules: &[String]| rules.iter().find(|r| matches_input(r, tool, input)).cloned();
    if let Some(rule) = find(deny) {
        return RuleDecision::Deny(rule);
    }
    match base {
        RuleDecision::Deny(_) | RuleDecision::Ask(_) => base,
        _ => find(ask).map_or(base, RuleDecision::Ask),
    }
}

#[cfg(test)]
mod tests;
