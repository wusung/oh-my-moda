//! 工具事件（[`TOOL_EVENTS`]）hook 的 `matcher`：名稱清單的解析、比對用的別名與載入警告（SA-346；REQ-309 FR-309-02）。
//!
//! 名稱清單須完整相符並區分大小寫（同 Claude Code）。以前一律當成正規表示式，靠部分相符而觸發的寫法
//! 不再觸發；這類名稱在載入時警告，否則使用者會以為檢查仍然有效。
use super::{HooksSettings, hook_events};
use crate::tool_names::{canonical, is_claude_code_only};
use std::collections::BTreeSet;
use std::path::Path;

/// `matcher` 比對工具名稱的事件；一行一筆、依字母序。
const TOOL_EVENTS: &[&str] = &[
    "PermissionRequest",
    "PostToolUse",
    "PostToolUseFailure",
    "PreToolUse",
];

/// hook 收到的工具名稱（payload 的 `tool_name`），大小寫須與實際相同；一行一筆、依字母序。
const TOOLS: &[&str] = &[
    "Agent",
    "AskUserQuestion",
    "Bash",
    "Edit",
    "EnterPlanMode",
    "EnterWorktreeTool",
    "ExitPlanMode",
    "ExitWorktreeTool",
    "Glob",
    "Grep",
    "ListMcpResourcesTool",
    "McpEvents",
    "Memory",
    "NotebookEdit",
    "Read",
    "ReadMcpResourceTool",
    "Skill",
    "StructuredOutput",
    "TaskCreate",
    "TaskGet",
    "TaskList",
    "TaskStop",
    "TaskUpdate",
    "WebFetch",
    "Write",
    "create_subagent",
    "get_subagent",
    "list_subagents",
    "sendmessage",
    "terminate_subagent",
    "todowrite",
];

/// （payload 的名稱, 在 Claude Code 的名稱）。名稱清單寫任何一個都符合，照 Claude Code 寫的設定才有作用。
const ALIASES: &[(&str, &str)] = &[
    ("Agent", "Task"),
    ("EnterWorktreeTool", "EnterWorktree"),
    ("ExitWorktreeTool", "ExitWorktree"),
    ("sendmessage", "SendMessage"),
    ("todowrite", "TodoWrite"),
];

/// `matcher` 是否比對工具名稱。
pub fn is_tool_event(event: &str) -> bool {
    TOOL_EVENTS.contains(&event)
}

/// `matcher` 是名稱清單時回傳其中的名稱（以 `,`、`|` 分開，略過空的項目）；其他寫法是正規表示式，回傳 `None`。
/// 空字串與 `*` 代表全部符合，由呼叫端先處理。
pub fn names(matcher: &str) -> Option<Vec<&str>> {
    let listed = |c: char| c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | ' ' | ',' | '|');
    matcher
        .chars()
        .all(listed)
        .then(|| matcher.split([',', '|']).map(str::trim).filter(|name| !name.is_empty()).collect())
}

/// 清單中的 `name` 是否指工具 `tool`（payload 的名稱）。
pub fn is_tool(name: &str, tool: &str) -> bool {
    name == tool || ALIASES.contains(&(tool, name))
}

/// 清單中永遠不會相符的名稱。
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Unknown {
    /// 可安全顯示的名稱。
    pub name: String,
    /// 建議的寫法。
    pub suggestion: Option<String>,
}

/// `matcher` 中不是工具的名稱，依名稱排序且不重複。正規表示式不檢查。
/// 完整的 MCP 工具名稱（`mcp__伺服器__工具`）在載入設定時無法確認是否存在，不列入。
pub fn unknown_tools(matcher: &str) -> Vec<Unknown> {
    let unknown: BTreeSet<Unknown> = names(matcher.trim()).into_iter().flatten().filter_map(check).collect();
    unknown.into_iter().collect()
}

fn check(name: &str) -> Option<Unknown> {
    let unknown = |suggestion| Some(Unknown { name: hook_events::display_name(name), suggestion });
    if let Some(rest) = name.strip_prefix("mcp__") {
        // 只寫伺服器：以前部分相符，會涵蓋它的所有工具。
        let server = rest.trim_end_matches('_');
        let whole_server = !rest.split_once("__").is_some_and(|(_, tool)| !tool.is_empty());
        return whole_server
            .then(|| unknown((!server.is_empty()).then(|| hook_events::display_name(&format!("mcp__{server}__.*")))))
            .flatten();
    }
    let known = TOOLS.iter().any(|tool| is_tool(name, tool)) || is_claude_code_only(name);
    let similar = || TOOLS.iter().find(|tool| canonical(tool) == canonical(name)).map(|tool| tool.to_string());
    (!known).then(|| unknown(similar())).flatten()
}

/// 單一設定檔中不是工具的名稱，每個（事件、名稱）一行，依事件與名稱排序。沒有 hook 的組不警告。
pub(super) fn unknown_tool_warnings(path: &Path, hooks: &HooksSettings) -> Vec<String> {
    let unknown: BTreeSet<(&str, Unknown)> = TOOL_EVENTS
        .iter()
        .flat_map(|event| hooks.hooks.get(*event).into_iter().flatten().map(move |group| (*event, group)))
        .filter(|(_, group)| !group.hooks.is_empty())
        .flat_map(|(event, group)| unknown_tools(&group.matcher).into_iter().map(move |unknown| (event, unknown)))
        .collect();
    // 專案層的候選路徑是相對路徑；訊息要顯示完整路徑。
    let path = std::path::absolute(path).unwrap_or_else(|_| path.to_path_buf());
    let line = |(event, Unknown { name, suggestion }): (&str, Unknown)| {
        let hint = suggestion.map(|s| format!(" Did you mean \"{s}\"?")).unwrap_or_default();
        format!(
            "{}: hooks.{event}: matcher \"{name}\" is not a tool name and never matches; \
             use the full tool name or a regular expression such as \"^Web\".{hint}",
            path.display()
        )
    };
    unknown.into_iter().map(line).collect()
}

/// 測試用：`name`（[`canonical`] 的形式）是否在 [`TOOLS`] 中。
#[cfg(test)]
pub(crate) fn lists(name: &str) -> bool {
    TOOLS.iter().any(|tool| canonical(tool) == name)
}

#[cfg(test)]
mod tests;
