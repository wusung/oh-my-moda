//! `ommd logs <id|name>` — show a background session's logs (REQ-104 FR-104-03).
//! Top-level form of `ommd background logs` for Claude Code parity.

use crate::*;

/// `ommd logs <id|name>` — show a background session's logs (REQ-104 FR-104-03).
pub(crate) fn run(id: String) {
    let store = commands::background::BackgroundSessionStore::with_default_dir();
    commands::background::logs_run(id, &store);
}

#[cfg(test)]
mod tests;
