//! `ommd attach <id|name>` — attach to a background session (REQ-104 FR-104-02).
//! Top-level form of `ommd background attach` for Claude Code parity.

use crate::*;

/// `ommd attach <id|name>` — attach to a background session (REQ-104 FR-104-02).
pub(crate) fn run(id: String) {
    let store = commands::background::BackgroundSessionStore::with_default_dir();
    commands::background::attach_run(id, &store);
}

#[cfg(test)]
mod tests;
