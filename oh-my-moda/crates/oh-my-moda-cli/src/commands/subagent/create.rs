use crate::*;

pub(crate) fn run(agent_type: String, isolation: String, agents: Option<String>, agents_file: bool, agent: &Agent) {
    // Load additional agent types if provided（REQ-035：safe mode 忽略；無效時 exit 1）。
    if let Some(agents_input) = agents {
        match oh_my_moda_agent::subagent::definitions::load_agents(&agents_input, agents_file, false) {
            oh_my_moda_agent::subagent::definitions::AgentsLoad::Loaded(defs) => {
                for def in defs {
                    agent.subagent_manager.register_agent_type(def);
                }
            }
            oh_my_moda_agent::subagent::definitions::AgentsLoad::Deprecated => {
                eprintln!("{}", oh_my_moda_agent::subagent::definitions::DEPRECATION_NOTICE);
            }
            oh_my_moda_agent::subagent::definitions::AgentsLoad::Failed(e) => {
                eprintln!("{}", e.render());
                std::process::exit(1);
            }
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
