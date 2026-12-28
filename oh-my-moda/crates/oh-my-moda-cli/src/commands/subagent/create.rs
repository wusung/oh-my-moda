use crate::*;

pub(crate) fn run(
    agent_type: String,
    isolation: String,
    agents: Option<String>,
    agents_file: bool,
    safe_mode: bool,
    agent: &Agent,
) {
    // Load additional agent types if provided（REQ-035：safe mode 忽略，不讀取、不驗證；
    // `--agents-file` 使用時於 stderr 印一次 deprecation；無效時 exit 1）。
    if !safe_mode {
        if let Some(agents_input) = agents {
            if !oh_my_moda_agent::subagent::definitions::apply_agents_load(
                agent,
                &agents_input,
                agents_file,
                false,
            ) {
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
