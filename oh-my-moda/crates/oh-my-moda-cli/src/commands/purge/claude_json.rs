//! Reading and updating `~/.claude.json` for `ommd purge` (D-165).
//!
//! The file belongs to the user and holds much more than project entries, so it
//! is handled as an untyped document: only entries under `projects` are ever
//! removed, and a file we cannot fully understand is an error, never "empty".

use serde_json::{Map, Value};
use std::collections::BTreeSet;
use std::fs::{self, File, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

const PROJECTS_KEY: &str = "projects";

/// A parsed `~/.claude.json`.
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
        let raw = match fs::read(path) {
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

    /// Whether any entry belongs to the project at `abs` (a canonical path).
    pub(super) fn has_project(&self, abs: &Path) -> bool {
        self.project_keys().any(|key| is_project(key, abs))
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

/// Remove the entries of the project at `abs` (a canonical path).
/// Returns the backup file, or `None` if there was nothing to remove.
pub(super) fn remove_project(path: &Path, abs: &Path) -> Result<Option<PathBuf>, String> {
    update(path, |key| is_project(key, abs))
}

/// Remove exactly the entries stored under `keys`. Returns the backup file, if one was needed.
pub(super) fn remove_keys(path: &Path, keys: &BTreeSet<&str>) -> Result<Option<PathBuf>, String> {
    update(path, |key| keys.contains(key))
}

/// Remove every project entry. Returns the backup file, if one was needed.
pub(super) fn clear_projects(path: &Path) -> Result<Option<PathBuf>, String> {
    update(path, |_| true)
}

/// A key names the project if it is its canonical path or, for keys recorded
/// through a symlink, resolves to it.
fn is_project(key: &str, abs: &Path) -> bool {
    let key = Path::new(key);
    key == abs || (key.is_absolute() && fs::canonicalize(key).is_ok_and(|p| p == abs))
}

/// Re-read the file, drop matching entries, back up, and replace it atomically.
fn update(path: &Path, remove: impl Fn(&str) -> bool) -> Result<Option<PathBuf>, String> {
    let mut data = ClaudeJson::load(path)?;
    if !data.remove_projects(remove) {
        return Ok(None);
    }
    let json = serde_json::to_vec_pretty(&data.root).map_err(|e| e.to_string())?;

    // Write to the real file so that a symlinked ~/.claude.json stays a link.
    let target = fs::canonicalize(path)
        .map_err(|e| format!("failed to resolve {}: {e}", path.display()))?;
    let permissions = fs::metadata(&target)
        .map_err(|e| format!("failed to read {}: {e}", target.display()))?
        .permissions();
    let backup = write_backup(path, &data.raw, &permissions)
        .map_err(|e| format!("failed to backup {}: {e}", path.display()))?;
    if let Err(e) = replace_file(&target, &json, permissions) {
        // The original is untouched, so this backup is redundant.
        let _ = fs::remove_file(&backup);
        return Err(format!("failed to write {}: {e}", target.display()));
    }
    Ok(Some(backup))
}

/// Replace `target` through a temporary file in the same directory. On failure
/// `target` is untouched and dropping the temporary file removes it.
fn replace_file(target: &Path, content: &[u8], permissions: fs::Permissions) -> io::Result<()> {
    let dir = target.parent().ok_or(io::ErrorKind::InvalidInput)?;
    let mut tmp = tempfile::NamedTempFile::new_in(dir)?;
    tmp.write_all(content)?;
    tmp.as_file().set_permissions(permissions)?;
    tmp.as_file().sync_all()?;
    tmp.persist(target).map_err(|e| e.error)?;
    Ok(())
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
