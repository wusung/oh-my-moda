//! Project entries in the user's own files (REQ-069 FR-069-08, FR-069-16): `~/.claude.json`,
//! `~/.ommd.json` (MCP servers, which may hold keys) and the trusted folders list.
//!
//! Entries are matched by path, never by prefix. Values are never printed.

use super::claude_json::{self, ClaudeJson};
use crate::commands::mcp::ommd_state_path;
use oh_my_moda_config::trust;
use std::collections::BTreeSet;
use std::ffi::{OsStr, OsString};
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Kind {
    ClaudeJson,
    OmmdJson,
    TrustedFolders,
}

/// One of the files and the project paths it had entries for when it was loaded.
pub(super) struct Store {
    pub(super) kind: Kind,
    pub(super) path: PathBuf,
    home: PathBuf,
    /// As stored; may include paths that no longer exist.
    pub(super) keys: Vec<OsString>,
}

/// The entries to remove.
pub(super) enum Which<'a> {
    /// Those of the project at this path (resolved).
    Project(&'a Path),
    /// Exactly those stored under these keys.
    Keys(&'a BTreeSet<&'a OsStr>),
    All,
}

/// A copy of a file from before entries were removed.
pub(super) struct Backup {
    pub(super) file: &'static str,
    pub(super) path: PathBuf,
}

/// Load all files. Any file that cannot be fully understood is an error.
pub(super) fn load(home: &Path) -> Result<[Store; 3], String> {
    let json = |kind, path: PathBuf| -> Result<Store, String> {
        let keys = ClaudeJson::load(&path)?.project_keys().map(OsString::from).collect();
        Ok(Store { kind, path, home: home.to_path_buf(), keys })
    };
    let list = trust::list_path(home);
    let folders = trust::folders(home).map_err(|e| format!("failed to read {}: {e}", list.display()))?;
    Ok([
        json(Kind::ClaudeJson, home.join(super::CLAUDE_JSON_NAME))?,
        json(Kind::OmmdJson, ommd_state_path())?,
        Store {
            kind: Kind::TrustedFolders,
            path: list,
            home: home.to_path_buf(),
            keys: folders.into_iter().map(PathBuf::into_os_string).collect(),
        },
    ])
}

impl Kind {
    /// The category of a plan item.
    pub(super) fn category(self) -> &'static str {
        match self {
            Kind::ClaudeJson => "~/.claude.json entry",
            Kind::OmmdJson => "~/.ommd.json entry",
            Kind::TrustedFolders => "trusted folder",
        }
    }

    pub(super) fn file(self) -> &'static str {
        match self {
            Kind::ClaudeJson => "~/.claude.json",
            Kind::OmmdJson => "~/.ommd.json",
            Kind::TrustedFolders => "~/.config/ommd/trusted-folders",
        }
    }

    /// What `--all --dry-run` says will be removed from [`Self::file`].
    pub(super) fn entry_name(self) -> &'static str {
        match self {
            Kind::ClaudeJson => ".claude.json entry",
            Kind::OmmdJson => ".ommd.json entry",
            Kind::TrustedFolders => "trusted folder",
        }
    }
}

impl Store {
    pub(super) fn has_project(&self, project: &Path) -> bool {
        self.keys.iter().any(|key| is_project(key, project))
    }

    /// Number of entries for folders below the project; `purge <path>` keeps them.
    pub(super) fn count_below(&self, project: &Path) -> usize {
        self.keys.iter().map(Path::new).filter(|key| key.starts_with(project) && *key != project).count()
    }

    /// Remove entries from the file as it is now. Returns the backup, if one was made.
    pub(super) fn remove(&self, which: Which) -> Result<Option<Backup>, String> {
        let selected = |key: &OsStr| match &which {
            Which::Project(project) => is_project(key, project),
            Which::Keys(keys) => keys.contains(key),
            Which::All => true,
        };
        if self.kind == Kind::TrustedFolders {
            return trust::forget(&self.home, |folder| selected(folder.as_os_str()))
                .map(|_| None)
                .map_err(|e| format!("failed to update {}: {e}", self.path.display()));
        }
        let backup = claude_json::update(&self.path, |key| selected(OsStr::new(key)))?;
        Ok(backup.map(|path| Backup { file: self.kind.file(), path }))
    }
}

/// A key names the project if it is its path or, for keys recorded through a
/// symlink, resolves to it.
pub(super) fn is_project(key: &OsStr, project: &Path) -> bool {
    let key = Path::new(key);
    key == project || (key.is_absolute() && fs::canonicalize(key).is_ok_and(|p| p == project))
}
