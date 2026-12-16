use crate::*;

pub(crate) fn run(id: String, session_manager: &oh_my_moda_agent::session::SessionManager) {
    // Kill is an alias for stop
    // Try to parse as UUID first, if it fails, treat as session name
    let session = if let Ok(uid) = Uuid::parse_str(&id) {
        // Try to find by UUID
        session_manager.get_session(&uid)
    } else {
        // Try to find by name
        let sessions = session_manager.list_sessions();
        sessions.into_iter()
            .find(|s| s.name.as_ref().map_or(false, |n| n.eq_ignore_ascii_case(&id)))
    };

    if let Some(session) = session {
        if let Err(e) = session_manager.kill_session(&session.id) {
            eprintln!("Failed to kill session: {}", e);
        } else {
            println!("Killed session {}", id);
        }
    } else {
        eprintln!("Session not found: {}", id);
        std::process::exit(1);
    }
}
