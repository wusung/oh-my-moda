use crate::*;
use crate::commands::background::BackgroundSessionStore;

/// `ommd background respawn [id]` — respawn a background session with the current
/// ommd version; `--all` respawns all background sessions (REQ-062 FR-062-06).
pub(crate) fn run(id: Option<String>, all: bool, store: &BackgroundSessionStore) {
    if all {
        let sessions = store.list();
        if sessions.is_empty() {
            println!("No background sessions to respawn.");
            return;
        }
        for session in &sessions {
            if let Err(e) = store.set_status(&session.id, "running") {
                eprintln!("Failed to respawn session {}: {e}", session.short_id);
                std::process::exit(1);
            }
        }
        println!(
            "Respawned {} background session(s) with ommd {}",
            sessions.len(),
            ommd_version()
        );
        return;
    }

    let id = match id {
        Some(id) => id,
        None => {
            // Respawn the most recently created session.
            let sessions = store.list();
            match sessions.into_iter().next() {
                Some(session) => {
                    if let Err(e) = store.set_status(&session.id, "running") {
                        eprintln!("Failed to respawn session: {e}");
                        std::process::exit(1);
                    }
                    println!(
                        "Respawned session {} with ommd {}",
                        session.short_id,
                        ommd_version()
                    );
                    return;
                }
                None => {
                    eprintln!("No background sessions to respawn");
                    std::process::exit(1);
                }
            }
        }
    };

    match store.set_status(&id, "running") {
        Ok(()) => println!("Respawned session {} with ommd {}", id, ommd_version()),
        Err(e) => {
            eprintln!("{e}");
            std::process::exit(1);
        }
    }
}
