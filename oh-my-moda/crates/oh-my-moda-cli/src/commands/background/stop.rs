use crate::*;
use crate::commands::background::BackgroundSessionStore;

/// `ommd background stop <id>` — stop a background session (conversation kept;
/// attach again later) (REQ-062 FR-062-04, NFR-062-03).
pub(crate) fn run(id: String, store: &BackgroundSessionStore) {
    match store.set_status(&id, "stopped") {
        Ok(()) => println!("Stopped session {}", id),
        Err(e) => {
            eprintln!("{e}");
            std::process::exit(1);
        }
    }
}
