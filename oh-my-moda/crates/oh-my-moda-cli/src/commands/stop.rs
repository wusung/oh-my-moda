//! `ommd stop <id>` — stop a background session (conversation kept) (REQ-104 FR-104-04).
//! Top-level form of `ommd background stop` for Claude Code parity.

use crate::*;

/// `ommd stop <id>` — stop a background session (REQ-104 FR-104-04).
pub(crate) fn run(id: String) {
    let store = commands::background::BackgroundSessionStore::with_default_dir();
    commands::background::stop_run(id, &store);
}

#[cfg(test)]
mod tests;
