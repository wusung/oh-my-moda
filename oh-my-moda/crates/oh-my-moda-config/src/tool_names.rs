//! 工具名稱與別名的唯一對照（D-095）：權限規則、`--allowed-tools`、`--disallowed-tools`、
//! 子代理的 `tools` 清單與已知工具檢查都用這一份。
//!
//! 不分大小寫；ommd 名稱與 Claude Code 名稱、有無 `Tool` 結尾視為相同：`EnterWorktreeTool` 與
//! `EnterWorktree`、`enter_plan_mode` 與 `EnterPlanMode`。新增內建工具時在 [`BUILTIN`] 加一行。

use crate::permission_rules::glob_match;

/// ommd 提供的工具（登記的名稱，小寫），以及為舊設定保留的名稱。
const BUILTIN: &[&str] = &[
    "agent",
    "askuserquestion",
    "bash",
    "create_subagent",
    "edit",
    "enterplanmode",
    "enterworktreetool",
    "exitplanmode",
    "exitworktreetool",
    "fs", // 已移除（D-182）；舊規則仍可寫，不警告也不換算成其他工具
    "get_subagent",
    "glob",
    "grep",
    "list_subagents",
    "listmcpresourcestool",
    "mcp", // 已移除的通用工具；deny、ask 仍涵蓋全部 MCP 工具
    "mcpevents",
    "memory",
    "notebookedit",
    "read",
    "readmcpresourcetool",
    "sandboxnetworkaccess", // SA-336：網域權限規則名稱，不送給模型的工具清單
    "sendmessage",
    "skill",
    "taskcreate",
    "taskget",
    "tasklist",
    "taskstop",
    "taskupdate",
    "terminate_subagent",
    "todowrite",
    "webfetch",
    "write",
];

/// Claude Code 有、ommd 沒有提供的工具：規則可以寫，不警告。
const CLAUDE_CODE_ONLY: &[&str] = &[
    "bashoutput",
    "croncreate",
    "crondelete",
    "cronlist",
    "killbash",
    "ls",
    "monitor",
    "multiedit",
    "notebookread",
    "remotetrigger",
    "slashcommand",
    "toolsearch",
    "websearch",
];

/// （別名, 正式名稱），都是 [`canonical`] 的形式。
const ALIASES: &[(&str, &str)] = &[("task", "agent")];

/// 裸名 deny `Agent` 另外涵蓋的工具，否則模型可以改用它們啟動子代理。
const SUBAGENT_TOOLS: [&str; 4] = ["createsubagent", "getsubagent", "listsubagents", "terminatesubagent"];

/// 可以比較的形式。MCP 工具名（`mcp__…`）與含 `*` 的規則只忽略大小寫。
pub fn canonical(name: &str) -> String {
    let lower = name.trim().to_ascii_lowercase();
    if lower.starts_with("mcp__") || lower.contains('*') {
        return lower;
    }
    let joined = lower.replace('_', "");
    let base = joined.strip_suffix("tool").filter(|base| !base.is_empty()).unwrap_or(&joined);
    ALIASES.iter().find(|(alias, _)| *alias == base).map_or(base, |(_, name)| name).to_string()
}

/// 單一檔案工具的路徑參數名稱。
pub fn path_key(tool: &str) -> &'static str {
    if canonical(tool) == "notebookedit" { "notebook_path" } else { "path" }
}

fn is_listed(list: &[&str], name: &str) -> bool {
    let name = canonical(name);
    list.iter().any(|known| canonical(known) == name)
}

/// ommd 提供的內建工具。
pub fn is_builtin(name: &str) -> bool {
    is_listed(BUILTIN, name)
}

/// Claude Code 有、ommd 沒有提供的工具。
pub(crate) fn is_claude_code_only(name: &str) -> bool {
    is_listed(CLAUDE_CODE_ONLY, name)
}

/// 規則可以寫的工具名稱（不含 MCP 工具）。
pub(crate) fn is_known(name: &str) -> bool {
    is_builtin(name) || is_claude_code_only(name)
}

/// 警告中列出的名稱。
pub(crate) fn hint() -> String {
    [BUILTIN, CLAUDE_CODE_ONLY].concat().join(", ")
}

/// 工具名稱含 `*`，但不是 `mcp__` 開頭的寫法，例如 `*`、`Ba*`。只有 deny、ask 規則可以使用（D-144）。
pub(crate) fn is_open_glob(rule: &str) -> bool {
    rule.contains('*') && !rule.starts_with("mcp__")
}

/// 規則的工具名是否指 `tool`。含 `*` 時比對完整名稱，符合任何一個名稱或別名即可。
pub fn matches(rule: &str, tool: &str) -> bool {
    let rule = canonical(rule);
    if !rule.contains('*') {
        return rule == canonical(tool);
    }
    let hit = |name: &str| glob_match(&rule, name);
    let base = canonical(tool);
    hit(&tool.to_ascii_lowercase())
        || hit(&base)
        || BUILTIN.iter().any(|name| hit(name) && canonical(name) == base)
        || ALIASES.iter().any(|(alias, name)| hit(alias) && *name == base)
}

/// 不帶內容的 deny 規則是否涵蓋 `tool`。
pub(crate) fn bare_deny_covers(rule: &str, tool: &str) -> bool {
    matches(rule, tool) || (canonical(rule) == "agent" && SUBAGENT_TOOLS.contains(&canonical(tool).as_str()))
}

#[cfg(test)]
mod tests;
