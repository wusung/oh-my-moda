use oh_my_moda_agent::subagent::AgentType;
use oh_my_moda_cli::filter::filter_by_label;
use super::{resolve_agent, ResolveError};

fn ambiguous(target: &str, candidates: &[&str]) -> Result<String, ResolveError> {
    Err(ResolveError::Ambiguous {
        target: target.to_string(),
        candidates: candidates.iter().map(|c| c.to_string()).collect(),
    })
}

fn mock_agent_types() -> Vec<AgentType> {
    vec![
        AgentType {
            name: "reviewer".to_string(),
            description: "Code reviewer".to_string(),
            prompt: "You review code.".to_string(),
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
            description: "Lead agent".to_string(),
            prompt: "You lead.".to_string(),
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
            name: "security-reviewer".to_string(),
            description: "Security reviewer".to_string(),
            prompt: "You review security.".to_string(),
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
fn test_resolve_agent_exact_name() {
    let types = mock_agent_types();
    assert_eq!(resolve_agent(&types, "reviewer"), Ok("reviewer".to_string()));
}

#[test]
fn test_resolve_agent_case_insensitive_exact() {
    let types = mock_agent_types();
    assert_eq!(resolve_agent(&types, "LEAD"), Ok("lead".to_string()));
}

#[test]
fn test_resolve_agent_label_substring() {
    let types = mock_agent_types();
    // "rev" matches "reviewer" and "security-reviewer"
    assert_eq!(resolve_agent(&types, "rev"), ambiguous("rev", &["reviewer", "security-reviewer"]));
    // "sec" matches only "security-reviewer"
    assert_eq!(resolve_agent(&types, "sec"), Ok("security-reviewer".to_string()));
}

#[test]
fn test_resolve_agent_not_found() {
    let types = mock_agent_types();
    let err = resolve_agent(&types, "nonexistent").unwrap_err();
    assert_eq!(
        err.to_string(),
        "agent not found: 'nonexistent'. Registered agent types: lead, reviewer, security-reviewer"
    );
}

/// 規則 2 有多個符合時只列這些，不混入規則 3 的部分比對。
#[test]
fn test_resolve_agent_case_variants() {
    let mut types = mock_agent_types();
    types.push(AgentType { name: "Reviewer".to_string(), ..types[0].clone() });
    assert_eq!(resolve_agent(&types, "Reviewer"), Ok("Reviewer".to_string()));
    let result = resolve_agent(&types, "REVIEWER");
    assert_eq!(result, ambiguous("REVIEWER", &["Reviewer", "reviewer"]));
    assert_eq!(
        result.unwrap_err().to_string(),
        "agent name 'REVIEWER' is ambiguous. Matching agent types: Reviewer, reviewer"
    );
}

#[test]
fn test_filter_by_label_still_works() {
    let types = mock_agent_types();
    let filtered = filter_by_label(types, "view");
    // "view" 同時出現在 "reviewer" 與 "security-reviewer"，兩者皆符合子字串比對
    assert_eq!(filtered.len(), 2);
    assert_eq!(filtered[0].name, "reviewer");
    assert_eq!(filtered[1].name, "security-reviewer");
}
