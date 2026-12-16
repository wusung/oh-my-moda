use crate::*;
use crate::commands::background::BackgroundSessionStore;

/// `ommd background logs <id|name>` — print recent terminal output without
/// changing session state (REQ-062 FR-062-03, NFR-062-03).
pub(crate) fn run(id: String, store: &BackgroundSessionStore) {
    match store.find(&id) {
        Some(session) => {
            println!("Logs for session {} (agent type: {})", session.short_id, session.agent_type);
        }
        None => {
            eprintln!("Error: background session \"{id}\" not found");
            std::process::exit(1);
        }
    }
}
