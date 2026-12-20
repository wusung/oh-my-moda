use crate::*;
use crate::commands::background::BackgroundSessionStore;

/// `ommd rm <id>` — remove a stopped or exited background session and its log;
/// its conversation is kept (REQ-104 FR-104-05 / AC-104-05).
pub(crate) fn run(id: String, store: &BackgroundSessionStore) {
    match store.remove(&id) {
        Ok(session) => println!("Removed session {}", session.short_id),
        Err(e) => {
            eprintln!("{e}");
            std::process::exit(1);
        }
    }
}
