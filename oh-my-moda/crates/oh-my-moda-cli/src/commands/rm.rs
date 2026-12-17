//! `ommd rm <id>` — remove a background session (only when stopped) (REQ-104 FR-104-05).
//! Top-level form of `ommd background rm` for Claude Code parity.

use crate::*;

/// `ommd rm <id>` — remove a background session (REQ-104 FR-104-05).
pub(crate) fn run(id: String) {
    let store = commands::background::BackgroundSessionStore::with_default_dir();
    commands::background::rm_run(id, &store);
}

#[cfg(test)]
mod tests;
