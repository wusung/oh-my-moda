//! Saved tool output of ommd's sessions, `<sessions>/<id>/tool-results/` (REQ-069 FR-069-17).

use oh_my_moda_agent::tool::output_limit::store::purge::{self, Contents};
use std::path::Path;

/// What `<sessions>/<id>/` holds.
pub(super) fn inspect(sessions: &Path, id: &str) -> Result<Contents, String> {
    purge::inspect(sessions, id).map_err(|e| format!("failed to read {}: {e}", sessions.join(id).display()))
}

/// Whether a file of a session item is its `tool-results` directory.
pub(super) fn is_dir(file: &Path) -> bool {
    file.file_name().is_some_and(|name| name == "tool-results")
}

/// Delete the output in `dir`, as found by [`inspect`]. Files ommd did not create stay.
pub(super) fn delete(dir: &Path) -> Result<(), String> {
    let session = dir.parent().and_then(|session| Some((session.parent()?, session.file_name()?.to_str()?)));
    let (sessions, id) = session.ok_or_else(|| format!("unexpected path {}", dir.display()))?;
    purge::remove(sessions, id).map(drop).map_err(|e| format!("failed to remove tool output in {}: {e}", dir.display()))
}
