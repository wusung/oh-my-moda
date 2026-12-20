use crate::*;
use crate::commands::background::BackgroundSessionStore;

/// `ommd stop <id>` — terminate the session's processes; the conversation is
/// kept so `attach` can open it again (REQ-104 FR-104-04 / AC-104-04).
pub(crate) fn run(id: String, store: &BackgroundSessionStore) {
    let mut session = store.find_or_err(&id).unwrap_or_else(|e| {
        eprintln!("{e}");
        std::process::exit(1);
    });
    let was_running = super::process::terminate(&session);
    // Re-read: the supervisor may have recorded its exit while we waited.
    session = store.find(&session.id).unwrap_or(session);
    session.status = "stopped".to_string();
    if let Err(e) = store.save(&session) {
        eprintln!("{e}");
        std::process::exit(1);
    }
    if was_running {
        println!("Stopped session {}", session.short_id);
    } else {
        println!("Stopped session {} (process was not running)", session.short_id);
    }
}
