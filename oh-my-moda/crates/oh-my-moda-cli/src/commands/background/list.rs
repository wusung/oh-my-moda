use crate::*;
use crate::commands::background::BackgroundSessionStore;

/// `ommd background agents` — list all background sessions (REQ-062 FR-062-01).
pub(crate) fn run(store: &BackgroundSessionStore) {
    let sessions = store.list();
    if sessions.is_empty() {
        println!("No background sessions.");
    } else {
        println!("Background sessions:");
        for session in sessions {
            println!(
                "- ID: {}  Name: {:?}  Status: {}  Created: {}  CWD: {}",
                session.short_id,
                session.name,
                session.status,
                session.created_unix,
                session.cwd.as_deref().unwrap_or("-"),
            );
        }
    }
}
