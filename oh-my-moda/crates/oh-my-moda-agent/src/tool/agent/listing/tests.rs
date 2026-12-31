//! REQ-332 FR-332-09、10：schema 列舉與 deny 的關係。

use super::super::AgentTool;
use crate::subagent::{AgentType, SubagentManager, DEFAULT_SUBAGENT_TYPE};
use crate::tool::Tool;
use oh_my_moda_config::settings::Settings;
use std::sync::Arc;

fn zt() -> AgentType {
    AgentType {
        name: "zt".into(),
        description: "Zt".into(),
        prompt: "p".into(),
        tools: vec!["read".into()],
        model: None,
        default_isolation: None,
        initial_prompt: None,
        disallowed_tools: None,
        effort: None,
        max_turns: None,
        permission_mode: None,
        is_builtin: false,
        skills: Default::default(),
        instructions: Default::default(),
        from_repo: false,
        mcp: Default::default(),
        hooks: Default::default(),
    }
}

fn tool_with_deny(deny: &[&str]) -> AgentTool {
    let mut settings = Settings::default();
    settings.permissions.deny = deny.iter().map(|s| s.to_string()).collect();
    let manager = Arc::new(SubagentManager::new(settings.clone()));
    manager.register_agent_type(zt());
    AgentTool::new(manager, &settings)
}

/// `subagent_type` 的 enum；沒有 enum 欄位回 `None`。
fn enum_of(tool: &AgentTool) -> Option<Vec<String>> {
    let schema = tool.input_schema();
    schema["properties"]["subagent_type"]
        .get("enum")
        .map(|e| e.as_array().unwrap().iter().map(|v| v.as_str().unwrap().to_string()).collect())
}

/// 全部代理都被 deny（`Agent` 不帶內容）→ 不輸出空的 enum。
#[test]
fn subagent_enum_is_omitted_when_every_agent_is_denied() {
    let tool = tool_with_deny(&["Agent"]);
    assert_eq!(enum_of(&tool), None);
}

/// 對照：只 deny 一個代理 → enum 仍在、含內建代理、不含被 deny 的名稱。
#[test]
fn subagent_enum_keeps_other_agents_and_drops_only_the_denied_one() {
    let tool = tool_with_deny(&["Agent(zt)"]);
    let names = enum_of(&tool).expect("enum 應存在");
    assert!(names.contains(&DEFAULT_SUBAGENT_TYPE.to_string()), "{names:?}");
    assert!(!names.contains(&"zt".to_string()), "{names:?}");
}
