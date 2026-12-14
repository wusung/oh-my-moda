use crate::*;

pub(crate) fn run(agent_type: String, isolation: String, agents: Option<String>, agents_file: bool, agent: &Agent) {
    // Load additional agent types if provided
    if let Some(agents_input) = agents {
        if let Err(e) = agent.subagent_manager.load_agent_types_from_json(&agents_input, agents_file) {
            eprintln!("Warning: failed to load agent types: {}", e);
        }
    }

    let isolation_mode = match isolation.as_str() {
        "none" => IsolationMode::None,
        "worktree" => IsolationMode::Worktree,
        "remote" => IsolationMode::Remote,
        _ => {
            eprintln!("Invalid isolation mode: {}, defaulting to 'none'", isolation);
            IsolationMode::None
        }
    };

    match agent.subagent_manager.create_subagent(&agent_type, Some(isolation_mode)) {
        Ok(subagent_id) => println!("Created subagent: {}", subagent_id),
        Err(e) => eprintln!("Error: {}", e),
    }
}
