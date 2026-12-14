use crate::*;

pub(crate) fn run(session_manager: &oh_my_moda_agent::session::SessionManager) {
    let sessions = session_manager.list_sessions();
    if sessions.is_empty() {
        println!("No background sessions.");
    } else {
        println!("Background sessions:");
        for session in sessions {
            let _worktree_display = session.worktree_path.as_ref()
                .map(|p| p.display().to_string())
                .unwrap_or_else(|| "-".to_string());
            println!("- ID: {}, Name: {:?}, Status: {}, Agent Type: {}",
                   session.id, session.name, session.status, session.agent_type);
        }
    }
}
