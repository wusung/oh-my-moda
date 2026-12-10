use crate::*;

pub(crate) fn run(uuid: String, agent: &Agent) {
    match Uuid::parse_str(&uuid) {
        Ok(id) => {
            if let Err(e) = agent.subagent_manager.terminate_subagent(&id) {
                eprintln!("Error: {}", e);
            } else {
                println!("Terminated subagent: {}", id);
            }
        }
        Err(e) => eprintln!("Invalid UUID: {}", e),
    }
}
