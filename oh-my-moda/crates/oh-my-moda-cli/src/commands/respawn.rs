//! `ommd respawn [id]` — respawn a background session (REQ-104 FR-104-06).
//! Omitted id respawns the last one. Top-level form of `ommd background respawn`.

use crate::*;

/// `ommd respawn [id]` — respawn a background session (REQ-104 FR-104-06).
pub(crate) fn run(id: Option<String>) {
    let store = commands::background::BackgroundSessionStore::with_default_dir();
    commands::background::respawn_run(id, false, &store);
}

#[cfg(test)]
mod tests;
