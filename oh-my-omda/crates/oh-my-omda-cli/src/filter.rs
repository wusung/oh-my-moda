use oh_my_omda_agent::subagent::AgentType;

/// Filter agent types by a case-insensitive substring match on the name.
pub fn filter_by_label(agents: Vec<AgentType>, label: &str) -> Vec<AgentType> {
    let needle = label.to_lowercase();
    agents
        .into_iter()
        .filter(|a| a.name.to_lowercase().contains(&needle))
        .collect()
}
