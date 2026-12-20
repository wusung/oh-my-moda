use crate::*;
use crate::commands::background::BackgroundSessionStore;

/// `ommd agents` — list all background sessions with their live status
/// (REQ-104 FR-104-01 / AC-104-01).
pub(crate) fn run(store: &BackgroundSessionStore) {
    let sessions = store.list();
    if sessions.is_empty() {
        println!("No background sessions.");
        return;
    }
    println!("Background sessions:");
    for session in sessions {
        let pid = match session.pid {
            Some(pid) if session.is_alive() => pid.to_string(),
            _ => "-".to_string(),
        };
        println!(
            "- ID: {}  Name: {:?}  Status: {}  PID: {}  Created: {}  CWD: {}",
            session.short_id,
            session.name,
            session.live_status(),
            pid,
            session.created_unix,
            session.cwd.as_deref().unwrap_or("-"),
        );
    }
}
