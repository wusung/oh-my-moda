use crate::*;

pub(crate) fn run(uuid: String, message: String, agent: &Agent) {
    match Uuid::parse_str(&uuid) {
        Ok(id) => {
            if let Err(e) = agent.subagent_manager.send_message(&id, &message) {
                eprintln!("Error: {}", e);
            } else {
                println!("Message sent to subagent: {}", id);
            }
        }
        Err(e) => eprintln!("Invalid UUID: {}", e),
    }
}
