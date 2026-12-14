use crate::*;

pub(crate) fn run(uuid: String, agent: &Agent) {
    match Uuid::parse_str(&uuid) {
        Ok(id) => {
            if let Some(subagent) = agent.subagent_manager.get_subagent(&id) {
                println!("Subagent {}:", id);
                println!("- Type: {}", subagent.agent_type);
                println!("- Isolation: {:?}", subagent.isolation);
                println!("- Status: {:?}", subagent.status);
            } else {
                eprintln!("Subagent not found: {}", id);
            }
        }
        Err(e) => eprintln!("Invalid UUID: {}", e),
    }
}
