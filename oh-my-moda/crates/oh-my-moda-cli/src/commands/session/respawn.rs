use crate::*;

/// Respawn a background session. When `id` is given, respawn that session (by UUID or
/// name). When omitted, respawn the most recently accessed session.
pub(crate) fn run(id: Option<String>, session_manager: &oh_my_moda_agent::session::SessionManager) {
    match id {
        Some(session_id) => {
            // Try to parse as UUID first, if it fails, treat as session name
            let session = if let Ok(uid) = Uuid::parse_str(&session_id) {
                session_manager.get_session(&uid)
            } else {
                let sessions = session_manager.list_sessions();
                sessions.into_iter().find(|s| {
                    s.name
                        .as_ref()
                        .map_or(false, |n| n.eq_ignore_ascii_case(&session_id))
                })
            };

            match session {
                Some(session) => {
                    if let Err(e) = session_manager.respawn_session(&session.id) {
                        eprintln!("Failed to respawn session: {}", e);
                    } else {
                        println!("Respawned session {}", session_id);
                    }
                }
                None => {
                    eprintln!("Session not found: {}", session_id);
                    std::process::exit(1);
                }
            }
        }
        None => match session_manager.get_most_recent_session() {
            Some(session) => {
                if let Err(e) = session_manager.respawn_session(&session.id) {
                    eprintln!("Failed to respawn session: {}", e);
                } else {
                    println!(
                        "Respawned most recent session {}",
                        session.id
                    );
                }
            }
            None => {
                eprintln!("No background sessions to respawn");
            }
        },
    }
}
