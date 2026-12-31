use super::*;
use crate::subagent::builtin;

fn mgr() -> SubagentManager {
    let settings = oh_my_moda_config::settings::Settings::default();
    SubagentManager::new(settings)
}

#[test]
fn cli_agent_not_found_errors() {
    let m = mgr();
    let err = resolve(&Some("nosuch".into()), &None, &m).unwrap_err();
    assert!(err.contains("--agent 'nosuch' not found."), "{err}");
    assert!(err.contains("Available agents:"), "{err}");
}

#[test]
fn settings_agent_missing_is_silent() {
    let m = mgr();
    assert!(resolve(&None, &Some("nosuch".into()), &m).unwrap().is_none());
}

#[test]
fn cli_agent_wins_over_settings() {
    let m = mgr();
    let at = AgentType {
        name: "cli-agent".into(),
        description: "d".into(),
        prompt: "CLI-PROMPT".into(),
        tools: vec![],
        model: None,
        default_isolation: None,
        initial_prompt: None,
        disallowed_tools: None,
        is_builtin: false,
        from_repo: false,
        mcp: Default::default(),
        hooks: Default::default(),
        effort: None,
        max_turns: None,
        permission_mode: None,
        skills: Default::default(),
        instructions: Default::default(),
    };
    m.register_agent_type(at.clone());
    let sa = resolve(&Some("cli-agent".into()), &Some("settings-agent".into()), &m)
        .unwrap()
        .unwrap();
    assert_eq!(sa.name, "cli-agent");
    assert_eq!(sa.prompt, "CLI-PROMPT");
    assert!(!sa.is_builtin);
}

#[test]
fn from_agent_type_empty_tools_is_none() {
    let at = AgentType {
        name: "x".into(),
        description: "d".into(),
        prompt: "p".into(),
        tools: vec![],
        model: None,
        default_isolation: None,
        initial_prompt: None,
        disallowed_tools: None,
        is_builtin: false,
        from_repo: false,
        mcp: Default::default(),
        hooks: Default::default(),
        effort: None,
        max_turns: None,
        permission_mode: None,
        skills: Default::default(),
        instructions: Default::default(),
    };
    let sa = SessionAgent::from_agent_type(&at);
    assert_eq!(sa.tools, None);
}

#[test]
fn builtin_agent_types_registered() {
    let m = mgr();
    let names = m.agent_type_names();
    for expected in ["default", "explorer", "general-purpose", "plan"] {
        assert!(names.contains(&expected.to_string()), "{names:?}");
    }
}

#[test]
fn agent_replaces_system_prompt_builtin_false() {
    let m = mgr();
    // 內建代理：prompt 非空但 is_builtin=true，不取代系統提示。
    let builtin_at = AgentType {
        name: "builtin-x".into(),
        description: "d".into(),
        prompt: "BUILTIN-PROMPT".into(),
        tools: vec![],
        model: None,
        default_isolation: None,
        initial_prompt: None,
        disallowed_tools: None,
        is_builtin: true,
        from_repo: false,
        mcp: Default::default(),
        hooks: Default::default(),
        effort: None,
        max_turns: None,
        permission_mode: None,
        skills: Default::default(),
        instructions: Default::default(),
    };
    assert!(!super::agent_replaces_system_prompt(&builtin_at));
    assert_eq!(super::agent_system_prompt(&builtin_at), None);

    // 非內建代理：prompt 非空，取代系統提示。
    let custom_at = AgentType {
        name: "custom-x".into(),
        description: "d".into(),
        prompt: "CUSTOM-PROMPT".into(),
        tools: vec![],
        model: None,
        default_isolation: None,
        initial_prompt: None,
        disallowed_tools: None,
        is_builtin: false,
        from_repo: false,
        mcp: Default::default(),
        hooks: Default::default(),
        effort: None,
        max_turns: None,
        permission_mode: None,
        skills: Default::default(),
        instructions: Default::default(),
    };
    assert!(super::agent_replaces_system_prompt(&custom_at));
    assert_eq!(super::agent_system_prompt(&custom_at), Some("CUSTOM-PROMPT".to_string()));

    // 空 prompt：不取代。
    let empty_at = AgentType {
        name: "empty-x".into(),
        description: "d".into(),
        prompt: "".into(),
        tools: vec![],
        model: None,
        default_isolation: None,
        initial_prompt: None,
        disallowed_tools: None,
        is_builtin: false,
        from_repo: false,
        mcp: Default::default(),
        hooks: Default::default(),
        effort: None,
        max_turns: None,
        permission_mode: None,
        skills: Default::default(),
        instructions: Default::default(),
    };
    assert!(!super::agent_replaces_system_prompt(&empty_at));
    assert_eq!(super::agent_system_prompt(&empty_at), None);
}
