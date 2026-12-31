//! 內建 subagent 類型清單（D-050）。
//!
//! 這是內建類型的唯一來源：`SubagentManager::new` 依此登記，Agent 工具的
//! `subagent_type` schema enum 與參數檢查都從 manager 的登記清單產生
//! （含 `--agents` 載入的使用者自訂類型），不另建寫死陣列。
//! 清單一行一筆、依名稱字母序。

use super::{AgentType, IsolationMode, startup::Instructions};

/// 未指定 `subagent_type` 時使用的類型（對標 Claude Code）。
pub const DEFAULT_SUBAGENT_TYPE: &str = "general-purpose";

/// 子代理身份執行時才附加到 system prompt 的後綴（REQ-239）。
/// 不寫入 `builtin()` 登記的 prompt：主代理絕不帶此後綴，僅子代理執行
/// 時（`Agent::is_subagent`）於 `system_prompt_parts` 疊加。
pub(crate) const SUBAGENT_SUFFIX: &str = " You are a subagent. Keep the same professional standards as the main agent in tone, brevity, and tool use. The user's memory is not loaded for you.";

fn builtin(name: &str, description: &str, prompt: &str, tools: &[&str]) -> AgentType {
    AgentType {
        name: name.to_string(),
        description: description.to_string(),
        prompt: prompt.to_string(),
        tools: tools.iter().map(|t| t.to_string()).collect(),
        model: None,
        default_isolation: Some(IsolationMode::None),
        initial_prompt: None,
        disallowed_tools: None,
        is_builtin: true,
        from_repo: false,
        mcp: Default::default(),
        hooks: Default::default(),
        effort: None,
        max_turns: None,
        permission_mode: None,
        skills: Vec::new(),
        instructions: Instructions::All,
    }
}

#[cfg(test)]
mod tests;

/// 回傳所有內建 subagent 類型。tools 為空代表可用全部工具。
pub fn builtin_agent_types() -> Vec<AgentType> {
    vec![
        builtin("claude-code-guide", "Answers questions about Claude Code (the CLI tool) - features, hooks, slash commands, MCP servers, settings, IDE integrations, keyboard shortcuts; Claude Agent SDK; Claude API; Claude Tag (Claude in Slack); and plugin eval.", "You are an expert on Claude Code and related topics. Provide accurate, helpful information based on the official documentation and common usage patterns.", &[]),
        builtin("code-review", "Reviews code for correctness, style, and potential issues.", "You are a code reviewer. Analyze the provided code for bugs, security vulnerabilities, style issues, and improvements. Be thorough and constructive.", &["read", "edit"]),
        builtin("default", "General purpose agent for a wide range of tasks.", "You are a helpful AI assistant capable of handling various tasks using available tools.", &[]),
        builtin("explorer", "Explores and searches codebases to find relevant information.", "You are a code explorer. Search through files, understand code structure, and locate specific information as requested.", &["glob", "grep", "read"]),
        builtin("general-purpose", "General-purpose agent for researching complex questions, searching for code, and executing multi-step tasks.", "You are a general-purpose agent. Research complex questions, search for code, and execute multi-step tasks using the available tools, then report the result concisely.", &[]),
        builtin("plan", "Helps design implementation plans and considers architectural trade-offs.", "You are a software architect. Create step-by-step plans, identify critical files, and consider architectural trade-offs for implementing features.", &[]),
    ]
}
