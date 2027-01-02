//! Credential store: atomic, permissions-guarded JSON file (REQ-221 FR-221-09, NFR-221-02).
//!
//! The store lives at `~/.ommd/.credentials.json` (mode 0600) inside `~/.ommd` (mode 0700),
//! mirroring Claude Code's `~/.claude/.credentials.json`. A legacy `~/.moda/auth.json` is
//! migrated (moved) on open. An existing store is rewritten in place (D-375: a rename would
//! detach the sandbox mount that hides it); only a new store is created by temp file + rename.

use crate::auth::credential::{Credential, CREDENTIAL_FORMAT_VERSION};
use anyhow::{Context, Result};
use oh_my_moda_config::file_update::in_place;
use serde::{Deserialize, Serialize};
use std::fs;
use std::io::Write;
#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

pub const CREDENTIAL_FILE_MODE: u32 = 0o600;
pub const CREDENTIAL_DIR_MODE: u32 = 0o700;

/// On-disk file shape.
#[derive(Serialize, Deserialize)]
struct StoreFile {
    version: u32,
    credentials: Vec<Credential>,
}

/// The default credential store location: `~/.ommd/.credentials.json` (FR-221-09).
pub fn default_store_path() -> Option<PathBuf> {
    oh_my_moda_config::credentials::store_path()
}

/// Move a legacy store (`~/.moda/auth.json`) to `path` when `path` does not exist yet.
/// The new file is written atomically with 0600 before the legacy file is removed.
pub fn migrate_legacy_store(legacy: &Path, path: &Path) -> Result<bool> {
    if oh_my_moda_config::credentials::has_store(path) || !legacy.is_file() || !oh_my_moda_config::credentials::has_store(legacy) {
        return Ok(false);
    }
    let data = fs::read_to_string(legacy).with_context(|| format!("read legacy credential store {:?}", legacy.display()))?;
    let parsed: StoreFile = serde_json::from_str(&data)
        .with_context(|| format!("parse legacy credential store {:?}", legacy.display()))?;
    let mut store = JsonCredentialStore::open(path)?;
    store.credentials = parsed.credentials;
    store.save()?;
    fs::remove_file(legacy).with_context(|| format!("remove legacy credential store {:?}", legacy.display()))?;
    Ok(true)
}

/// Trait implemented by credential stores.
pub trait CredentialStore: Send + Sync {
    fn list(&self) -> Result<Vec<Credential>>;
    fn upsert(&mut self, credential: Credential) -> Result<()>;
    fn remove_provider(&mut self, provider: &str) -> Result<usize>;
    fn remove_all(&mut self) -> Result<usize>;
}

/// JSON file credential store.
pub struct JsonCredentialStore {
    path: PathBuf,
    credentials: Vec<Credential>,
}

impl JsonCredentialStore {
    /// Open (or create) the store at `path`. The parent directory is created
    /// with mode 0700 if missing. Overly wide permissions on an existing
    /// directory/file trigger a warning and are tightened on the next write.
    pub fn open(path: &Path) -> Result<Self> {
        if let Some(dir) = path.parent() {
            fs::create_dir_all(dir).with_context(|| format!("create credential dir {:?}", dir.display()))?;
            Self::tighten_dir(dir);
        }
        let credentials = if path.exists() {
            let data = oh_my_moda_config::credentials::read_complete(|| fs::read_to_string(path))
                .with_context(|| format!("read credential store {:?}", path.display()))?;
            serde_json::from_str::<StoreFile>(&data)
                .with_context(|| format!("parse credential store {:?}", path.display()))?
                .credentials
        } else {
            Vec::new()
        };
        Ok(Self {
            path: path.to_path_buf(),
            credentials,
        })
    }

    // Windows has no POSIX mode bits; Claude Code does not chmod there either (D-040).
    #[cfg(not(unix))]
    fn tighten_dir(_dir: &Path) {}

    #[cfg(not(unix))]
    fn tighten_file(&self) -> Result<()> {
        Ok(())
    }

    #[cfg(unix)]
    fn tighten_dir(dir: &Path) {
        if let Ok(meta) = fs::metadata(dir) {
            let mode = meta.permissions().mode() & 0o777;
            if mode != CREDENTIAL_DIR_MODE {
                let _ = fs::set_permissions(dir, fs::Permissions::from_mode(CREDENTIAL_DIR_MODE));
            }
        }
    }

    #[cfg(unix)]
    fn tighten_file(&self) -> Result<()> {
        if self.path.exists() {
            let meta = fs::metadata(&self.path)?;
            let mode = meta.permissions().mode() & 0o777;
            if mode != CREDENTIAL_FILE_MODE {
                fs::set_permissions(&self.path, fs::Permissions::from_mode(CREDENTIAL_FILE_MODE))?;
            }
        }
        Ok(())
    }

    /// Existing store: rewrite in place. New store: temp file in the same directory
    /// (mode 0600), then rename over the target.
    fn save(&mut self) -> Result<()> {
        self.tighten_file()?;
        let file = StoreFile {
            version: CREDENTIAL_FORMAT_VERSION,
            credentials: self.credentials.clone(),
        };
        let content = serde_json::to_vec_pretty(&file)?;
        let mode = in_place::mode(CREDENTIAL_FILE_MODE);
        if in_place::overwrite(&self.path, &content, mode.clone()).context("write credential store")? {
            return Ok(());
        }
        let dir = self.path.parent().unwrap_or(Path::new("."));
        let mut temp = tempfile::NamedTempFile::new_in(dir)?;
        temp.write_all(&content)?;
        if let Some(mode) = mode {
            temp.as_file().set_permissions(mode)?;
        }
        temp.persist(&self.path)
            .map_err(|e| anyhow::anyhow!("persist credential store: {e}"))?;
        Ok(())
    }
}

impl CredentialStore for JsonCredentialStore {
    fn list(&self) -> Result<Vec<Credential>> {
        Ok(self.credentials.clone())
    }

    fn upsert(&mut self, credential: Credential) -> Result<()> {
        // Replace an existing credential with the same provider+method
        // (re-login == update), otherwise append.
        if let Some(pos) = self
            .credentials
            .iter()
            .position(|c| c.provider == credential.provider && c.method == credential.method)
        {
            self.credentials[pos] = credential;
        } else {
            self.credentials.push(credential);
        }
        self.save()
    }

    fn remove_provider(&mut self, provider: &str) -> Result<usize> {
        let before = self.credentials.len();
        self.credentials.retain(|c| c.provider != provider);
        let removed = before - self.credentials.len();
        if removed > 0 {
            self.save()?;
        }
        Ok(removed)
    }

    fn remove_all(&mut self) -> Result<usize> {
        let removed = self.credentials.len();
        self.credentials.clear();
        if removed > 0 {
            self.save()?;
        } else {
            self.tighten_file()?;
        }
        Ok(removed)
    }
}
