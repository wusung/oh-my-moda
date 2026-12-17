//! `ommd agents` — list all background sessions (id, name, status) (REQ-104 FR-104-01).
//! Top-level form of `ommd background agents` for Claude Code parity.

use crate::*;

/// `ommd agents` — list all background sessions (REQ-104 FR-104-01).
pub(crate) fn run() {
    let store = commands::background::BackgroundSessionStore::with_default_dir();
    commands::background::agents_run(&store);
}

#[cfg(test)]
mod tests;
