//! Saved tool output and subagent transcripts of ommd's sessions, `<sessions>/<id>/tool-results/` and
//! `<sessions>/<id>/subagents/` (REQ-069 FR-069-17).

use oh_my_moda_agent::tool::output_limit::store::purge::{self, Contents};
use oh_my_moda_agent::tool::output_limit::store::{DIR_NAME, SUBAGENTS_DIR_NAME};
use std::path::Path;

/// What `<sessions>/<id>/` holds.
pub(super) fn inspect(sessions: &Path, id: &str) -> Result<Contents, String> {
    purge::inspect(sessions, id).map_err(|e| format!("failed to read {}: {e}", sessions.join(id).display()))
}

/// Whether a file of a session item is one of the directories listed by [`inspect`].
pub(super) fn is_dir(file: &Path) -> bool {
    file.file_name().is_some_and(|name| name == DIR_NAME || name == SUBAGENTS_DIR_NAME)
}

/// Delete ommd's files in `dir`, as found by [`inspect`]. Files ommd did not create stay.
pub(super) fn delete(dir: &Path) -> Result<(), String> {
    purge::remove(dir).map(drop).map_err(|e| format!("failed to remove session data in {}: {e}", dir.display()))
}
