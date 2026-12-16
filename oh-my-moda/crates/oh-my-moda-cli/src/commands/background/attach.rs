use crate::*;
use crate::commands::background::BackgroundSessionStore;

/// `ommd background attach <id|name>` — attach terminal to a background session
/// (REQ-062 FR-062-02, NFR-062-03).
pub(crate) fn run(id: String, store: &BackgroundSessionStore) {
    match store.find(&id) {
        Some(session) => {
            if let Err(e) = store.set_status(&session.id, "running") {
                eprintln!("Failed to attach to session: {e}");
                std::process::exit(1);
            }
            println!("Attached to session {}", id);
        }
        None => {
            eprintln!("Error: background session \"{id}\" not found");
            std::process::exit(1);
        }
    }
}
