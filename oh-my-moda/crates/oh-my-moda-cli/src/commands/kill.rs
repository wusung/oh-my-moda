//! `ommd kill <id>` — kill a background session (alias for stop) (REQ-104 FR-104-04).
//! Top-level form of `ommd background kill` for Claude Code parity.

use crate::*;

/// `ommd kill <id>` — kill a background session (alias for stop) (REQ-104 FR-104-04).
pub(crate) fn run(id: String) {
    let store = commands::background::BackgroundSessionStore::with_default_dir();
    commands::background::kill_run(id, &store);
}

#[cfg(test)]
mod tests;
