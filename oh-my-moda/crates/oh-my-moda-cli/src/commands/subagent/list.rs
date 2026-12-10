use crate::*;

pub(crate) fn run(agent: &Agent) {
    let subagents = agent.subagent_manager.list_subagents();
    if subagents.is_empty() {
        println!("No active subagents.");
    } else {
        println!("Active subagents:");
        for subagent in subagents {
            println!("- {}: {} (isolation: {:?}, status: {:?})", subagent.id, subagent.agent_type, subagent.isolation, subagent.status);
        }
    }
}
