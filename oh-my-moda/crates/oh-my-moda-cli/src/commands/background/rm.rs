use crate::*;
use crate::commands::background::BackgroundSessionStore;

/// `ommd background rm <id>` — remove a background session only when it has
/// stopped; its conversation is kept (REQ-062 FR-062-05, NFR-062-02, NFR-062-03).
pub(crate) fn run(id: String, store: &BackgroundSessionStore) {
    match store.remove(&id) {
        Ok(()) => println!("Removed session {}", id),
        Err(e) => {
            eprintln!("{e}");
            std::process::exit(1);
        }
    }
}
