//! Which project `ommd purge [path]` is about (REQ-069 FR-069-06).

use oh_my_moda_config::permission::resolve::{is_absent, resolve_path};
use std::fs;
use std::path::{Path, PathBuf};

/// The absolute path without symlinks. A project directory that is gone still has data under its
/// old path (as in Claude Code): the part that exists is resolved and the rest is kept as written.
pub(super) fn resolve(path: &Path) -> Result<PathBuf, String> {
    match fs::canonicalize(path) {
        Err(e) if is_absent(&e) => {
            resolve_path(path, Path::new("")).ok_or_else(|| format!("cannot resolve path: {}", path.display()))
        }
        result => result.map_err(|e| format!("cannot open {}: {e}", path.display())),
    }
}
