#[cfg(test)]
mod tests {
    use oh_my_moda_agent::subagent::AgentType;
    use oh_my_moda_cli::filter::filter_by_label;

    fn mock_agent_types() -> Vec<AgentType> {
        vec![
            AgentType {
                name: "swe-1".to_string(),
                description: "".to_string(),
                prompt: "".to_string(),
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
            },
            AgentType {
                name: "lead".to_string(),
                description: "".to_string(),
                prompt: "".to_string(),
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
            },
            AgentType {
                name: "pm".to_string(),
                description: "".to_string(),
                prompt: "".to_string(),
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
            },
        ]
    }

    #[test]
    fn test_agent_prompt_label_filter() {
        let filtered = filter_by_label(mock_agent_types(), "swe");
        assert_eq!(filtered.len(), 1);
        assert_eq!(filtered[0].name, "swe-1");
    }

    #[test]
    fn test_agent_prompt_label_filter_case_insensitive() {
        let filtered = filter_by_label(mock_agent_types(), "LEAD");
        assert_eq!(filtered.len(), 1);
        assert_eq!(filtered[0].name, "lead");
    }

    #[test]
    fn test_agent_prompt_label_filter_no_match() {
        let filtered = filter_by_label(mock_agent_types(), "nonexistent-xyz");
        assert!(filtered.is_empty());
    }

    #[test]
    fn test_agent_prompt_json_output() {
        let agent_types = vec![mock_agent_types().into_iter().next().unwrap()];
        let json_output = serde_json::to_string_pretty(&agent_types).unwrap();
        assert!(json_output.contains("\"name\": \"swe-1\""));
    }
}
