//! Reading and updating `~/.claude.json` (D-165) and `~/.ommd.json` (SA-344) for `ommd purge`.
//! Both keep one entry per project path under `projects`.
//!
//! The files belong to the user and hold much more than project entries, so they
//! are handled as untyped documents: only entries under `projects` are ever
//! removed, and a file we cannot fully understand is an error, never "empty".

use oh_my_moda_config::{file_update, link_registry};
use serde_json::{Map, Value};
use std::fs::{self, File, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

const PROJECTS_KEY: &str = "projects";

/// A parsed file.
#[derive(Debug, Default)]
pub(super) struct ClaudeJson {
    root: Map<String, Value>,
    /// Exact bytes `root` was parsed from; written to the backup.
    raw: Vec<u8>,
}

impl ClaudeJson {
    /// Load the file. A missing file has no entries; an unreadable file, invalid
    /// JSON, or an unexpected shape is an error.
    pub(super) fn load(path: &Path) -> Result<Self, String> {
        let raw = match link_registry::read(path) {
            Ok(raw) => raw,
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(Self::default()),
            Err(e) => return Err(format!("failed to read {}: {e}", path.display())),
        };
        let root = match serde_json::from_slice(&raw) {
            Ok(Value::Object(root)) => root,
            Ok(_) => return Err(format!("{} is not a JSON object", path.display())),
            Err(e) => return Err(format!("{} is not valid JSON: {e}", path.display())),
        };
        if root.get(PROJECTS_KEY).is_some_and(|p| !p.is_object()) {
            return Err(format!("\"{PROJECTS_KEY}\" in {} is not a JSON object", path.display()));
        }
        Ok(Self { root, raw })
    }

    /// Project keys exactly as stored.
    pub(super) fn project_keys(&self) -> impl Iterator<Item = &String> {
        self.root.get(PROJECTS_KEY).and_then(Value::as_object).into_iter().flat_map(Map::keys)
    }

    /// Drop the entries matching `remove`. Returns whether anything changed.
    fn remove_projects(&mut self, remove: impl Fn(&str) -> bool) -> bool {
        let Some(projects) = self.root.get_mut(PROJECTS_KEY).and_then(Value::as_object_mut) else {
            return false;
        };
        let before = projects.len();
        projects.retain(|key, _| !remove(key));
        projects.len() != before
    }
}

/// Drop the entries matching `remove` from the file as it is now, back it up, and replace it
/// atomically. Returns the backup file, or `None` if there was nothing to remove.
/// Other ommd processes wait; a change by any other program is picked up, not overwritten.
pub(super) fn update(path: &Path, remove: impl Fn(&str) -> bool) -> Result<Option<PathBuf>, String> {
    let attempt = || try_update(path, &remove).map_err(io::Error::other);
    file_update::locked(path, attempt).map_err(|e| e.to_string())
}

/// `None` if the file was changed by someone else in the meantime.
fn try_update(path: &Path, remove: impl Fn(&str) -> bool) -> Result<Option<Option<PathBuf>>, String> {
    let mut data = ClaudeJson::load(path)?;
    if !data.remove_projects(remove) {
        return Ok(Some(None));
    }
    let json = serde_json::to_vec_pretty(&data.root).map_err(|e| e.to_string())?;

    // Write to the real file so that a symlinked file stays a link.
    let target = link_registry::canonicalize(path)
        .map_err(|e| format!("failed to resolve {}: {e}", path.display()))?;
    let permissions = fs::metadata(&target)
        .map_err(|e| format!("failed to read {}: {e}", target.display()))?
        .permissions();
    let backup = write_backup(path, &data.raw, &permissions)
        .map_err(|e| format!("failed to backup {}: {e}", path.display()))?;
    let replaced = file_update::replace_if_unchanged(&target, &data.raw, &json, Some(permissions));
    if !matches!(replaced, Ok(true)) {
        // The original is untouched, so this backup is redundant.
        let _ = fs::remove_file(&backup);
    }
    match replaced {
        Ok(replaced) => Ok(replaced.then_some(Some(backup))),
        Err(e) => Err(format!("failed to write {}: {e}", target.display())),
    }
}

/// Save `content` as `<path>.purge.bak`, or the first free `.purge.bak.<n>`.
fn write_backup(path: &Path, content: &[u8], permissions: &fs::Permissions) -> io::Result<PathBuf> {
    let (mut file, backup) = create_backup_file(path, permissions)?;
    if let Err(e) = file.write_all(content).and_then(|()| file.sync_all()) {
        let _ = fs::remove_file(&backup);
        return Err(e);
    }
    Ok(backup)
}

/// Create the backup file exclusively, never wider than `permissions`.
fn create_backup_file(path: &Path, permissions: &fs::Permissions) -> io::Result<(File, PathBuf)> {
    let mut options = OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};
        options.mode(permissions.mode() & 0o777);
    }
    #[cfg(not(unix))]
    let _ = permissions;

    let mut n = 0u32;
    loop {
        let mut name = path.as_os_str().to_owned();
        name.push(".purge.bak");
        if n > 0 {
            name.push(format!(".{n}"));
        }
        match options.open(&name) {
            Ok(file) => return Ok((file, name.into())),
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => n += 1,
            Err(e) => return Err(e),
        }
    }
}

#[cfg(test)]
mod tests;
