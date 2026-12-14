/// Respawn a single background session: the most recently accessed session that is
/// stopped or terminated.
pub(crate) fn run(session_manager: &oh_my_moda_agent::session::SessionManager) {
    if let Err(e) = session_manager.respawn_one_session() {
        eprintln!("Failed to respawn one session: {}", e);
    } else {
        println!("Respawned one session");
    }
}
