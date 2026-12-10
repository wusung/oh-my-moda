use crate::*;

pub(crate) fn run(id: Option<String>, all: bool, session_manager: &oh_my_moda_agent::session::SessionManager) {
    if all {
        match session_manager.respawn_all_sessions() {
            Ok(count) => {
                println!("Respawned {} sessions", count);
            }
            Err(e) => {
                eprintln!("Failed to respawn sessions: {}", e);
            }
        }
    } else if let Some(session_id) = id {
        // Try to parse as UUID first, if it fails, treat as session name
        let session = if let Ok(uid) = Uuid::parse_str(&session_id) {
            // Try to find by UUID
            session_manager.get_session(&uid)
        } else {
            // Try to find by name
            let sessions = session_manager.list_sessions();
            sessions.into_iter()
                .find(|s| s.name.as_ref().map_or(false, |n| n.eq_ignore_ascii_case(&session_id)))
        };

        if let Some(session) = session {
            if let Err(e) = session_manager.respawn_session(&session.id) {
                eprintln!("Failed to respawn session: {}", e);
            } else {
                println!("Respawned session {}", session_id);
            }
        } else {
            eprintln!("Session not found: {}", session_id);
        }
    } else {
        // If neither id nor all is specified, respawn all stopped sessions (default behavior)
        match session_manager.respawn_all_sessions() {
            Ok(count) => {
                println!("Respawned {} sessions", count);
            }
            Err(e) => {
                eprintln!("Failed to respawn sessions: {}", e);
            }
        }
    }
}
