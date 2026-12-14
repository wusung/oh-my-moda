/// Create a new background session and print its session ID.
pub(crate) fn run(
    name: Option<String>,
    agent_type: &str,
    session_manager: &oh_my_moda_agent::session::SessionManager,
) {
    match session_manager.create_session(name, agent_type, None) {
        Ok(id) => println!("{}", id),
        Err(e) => eprintln!("Failed to create session: {}", e),
    }
}
