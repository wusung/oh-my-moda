use oh_my_moda_agent::subagent::AgentType;
use oh_my_moda_cli::filter::filter_by_label;
use super::resolve_agent;

fn mock_agent_types() -> Vec<AgentType> {
    vec![
        AgentType {
            name: "reviewer".to_string(),
            description: "Code reviewer".to_string(),
            prompt: "You review code.".to_string(),
            tools: vec![],
            default_isolation: None,
        },
        AgentType {
            name: "lead".to_string(),
            description: "Lead agent".to_string(),
            prompt: "You lead.".to_string(),
            tools: vec![],
            default_isolation: None,
        },
        AgentType {
            name: "security-reviewer".to_string(),
            description: "Security reviewer".to_string(),
            prompt: "You review security.".to_string(),
            tools: vec![],
            default_isolation: None,
        },
    ]
}

#[test]
fn test_resolve_agent_exact_name() {
    let types = mock_agent_types();
    assert_eq!(resolve_agent(&types, "reviewer"), Some("reviewer".to_string()));
}

#[test]
fn test_resolve_agent_case_insensitive_exact() {
    let types = mock_agent_types();
    assert_eq!(resolve_agent(&types, "LEAD"), Some("lead".to_string()));
}

#[test]
fn test_resolve_agent_label_substring() {
    let types = mock_agent_types();
    // "rev" matches "reviewer" and "security-reviewer" -> ambiguous -> None
    assert_eq!(resolve_agent(&types, "rev"), None);
    // "sec" matches only "security-reviewer"
    assert_eq!(resolve_agent(&types, "sec"), Some("security-reviewer".to_string()));
}

#[test]
fn test_resolve_agent_not_found() {
    let types = mock_agent_types();
    assert_eq!(resolve_agent(&types, "nonexistent"), None);
}

#[test]
fn test_resolve_agent_empty_target() {
    let types = mock_agent_types();
    // Empty string is a substring of every name -> ambiguous -> None
    assert_eq!(resolve_agent(&types, ""), None);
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
