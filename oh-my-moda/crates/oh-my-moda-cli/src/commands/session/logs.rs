use crate::*;

pub(crate) fn run(id: String, session_manager: &oh_my_moda_agent::session::SessionManager) {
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
        match session_manager.get_session_logs(&session.id) {
            Ok(logs) => {
                println!("{}", oh_my_moda_agent::terminal_text::for_stdout(&logs));
            }
            Err(e) => eprintln!("Failed to get logs for session: {}", oh_my_moda_agent::terminal_text::for_stderr(&e.to_string())),
        }
    } else {
        eprintln!("Session not found: {}", id);
        std::process::exit(1);
    }
}
