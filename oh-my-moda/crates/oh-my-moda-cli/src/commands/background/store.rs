use crate::*;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;
use uuid::Uuid;

/// On-disk record of a background session (one JSON file per session).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BackgroundSessionRecord {
    /// Full session UUID.
    pub id: String,
    /// Short id (first 8 hex chars) that `--bg` prints and `attach`/`logs`/etc. accept.
    pub short_id: String,
    /// Optional display name.
    pub name: Option<String>,
    /// "running" or "stopped".
    pub status: String,
    /// Unix epoch seconds when the session was created.
    pub created_unix: u64,
    /// Working directory the session was created in.
    pub cwd: Option<String>,
    /// Agent type used for respawn.
    pub agent_type: String,
}

/// File-based store of background sessions (one JSON file per session).
/// Lives under `~/.moda/background-sessions` (overridable via OMMD_SESSIONS_DIR sibling
/// convention: `OMMD_BACKGROUND_SESSIONS_DIR`).
pub struct BackgroundSessionStore {
    dir: PathBuf,
}

impl BackgroundSessionStore {
    /// Directory used for background session files.
    /// Override with the `OMMD_BACKGROUND_SESSIONS_DIR` environment variable;
    /// defaults to `~/.moda/background-sessions`.
    pub fn default_dir() -> PathBuf {
        if let Some(dir) = oh_my_moda_config::env::lookup_env("OMMD_BACKGROUND_SESSIONS_DIR") {
            if !dir.is_empty() {
                return PathBuf::from(dir);
            }
        }
        dirs::home_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join(".moda")
            .join("background-sessions")
    }

    pub fn new(dir: PathBuf) -> Self {
        Self { dir }
    }

    pub fn with_default_dir() -> Self {
        Self::new(Self::default_dir())
    }

    fn record_path(&self, id: &Uuid) -> PathBuf {
        self.dir.join(format!("{}.json", id))
    }

    fn short_id(id: &Uuid) -> String {
        id.simple().to_string()[..8].to_string()
    }

    /// Create a new background session record and return its short id.
    pub fn create(
        &self,
        name: Option<String>,
        cwd: Option<String>,
        agent_type: &str,
    ) -> Result<String, String> {
        oh_my_moda_config::env::ensure_dir_700(&self.dir)
            .map_err(|e| format!("cannot create background session dir: {e}"))?;
        let id = Uuid::new_v4();
        let short_id = Self::short_id(&id);
        let record = BackgroundSessionRecord {
            id: id.to_string(),
            short_id: short_id.clone(),
            name,
            status: "running".to_string(),
            created_unix: now_unix(),
            cwd,
            agent_type: agent_type.to_string(),
        };
        let serialized = serde_json::to_string_pretty(&record)
            .map_err(|e| format!("cannot serialize background session: {e}"))?;
        let path = self.record_path(&id);
        oh_my_moda_agent::cli_session_store::atomic_write(&path, &serialized)
            .map_err(|e| format!("cannot write background session: {e}"))?;
        Ok(short_id)
    }

    /// List all background sessions, newest first.
    pub fn list(&self) -> Vec<BackgroundSessionRecord> {
        let mut out = Vec::new();
        if !self.dir.exists() {
            return out;
        }
        if let Ok(entries) = fs::read_dir(&self.dir) {
            for entry in entries.flatten() {
                let path = entry.path();
                if path.extension().map_or(false, |e| e == "json") {
                    if let Ok(raw) = fs::read_to_string(&path) {
                        if let Ok(record) = serde_json::from_str::<BackgroundSessionRecord>(&raw) {
                            out.push(record);
                        }
                    }
                }
            }
        }
        out.sort_by(|a, b| b.created_unix.cmp(&a.created_unix));
        out
    }

    /// Resolve `ref` (short id prefix, full UUID, or name prefix) to a record.
    pub fn find(&self, ref_: &str) -> Option<BackgroundSessionRecord> {
        let trimmed = ref_.trim();
        if trimmed.is_empty() {
            return None;
        }
        // Exact UUID or short id (exact or prefix).
        if let Ok(uid) = Uuid::parse_str(trimmed) {
            return self.get(&uid);
        }
        let sessions = self.list();
        // short id prefix match
        if let Some(s) = sessions
            .iter()
            .find(|s| s.short_id.starts_with(trimmed))
            .cloned()
        {
            return Some(s);
        }
        // name prefix match (case-insensitive)
        sessions
            .into_iter()
            .find(|s| {
                s.name
                    .as_ref()
                    .map_or(false, |n| n.to_lowercase().starts_with(&trimmed.to_lowercase()))
            })
    }

    fn get(&self, id: &Uuid) -> Option<BackgroundSessionRecord> {
        let path = self.record_path(id);
        fs::read_to_string(&path)
            .ok()
            .and_then(|raw| serde_json::from_str::<BackgroundSessionRecord>(&raw).ok())
    }

    /// Set the status of the session identified by `ref_`.
    pub fn set_status(&self, ref_: &str, status: &str) -> Result<(), String> {
        let session = self.find(ref_).ok_or_else(|| {
            format!(
                "Error: background session \"{ref_}\" not found",
            )
        })?;
        let mut record = session;
        record.status = status.to_string();
        let id = Uuid::parse_str(&record.id).map_err(|e| format!("invalid id: {e}"))?;
        let serialized = serde_json::to_string_pretty(&record)
            .map_err(|e| format!("cannot serialize background session: {e}"))?;
        oh_my_moda_agent::cli_session_store::atomic_write(&self.record_path(&id), &serialized)
            .map_err(|e| format!("cannot write background session: {e}"))?;
        Ok(())
    }

    /// Remove the session identified by `ref_`. Only allowed when stopped.
    pub fn remove(&self, ref_: &str) -> Result<(), String> {
        let session = self.find(ref_).ok_or_else(|| {
            format!(
                "Error: background session \"{ref_}\" not found",
            )
        })?;
        if session.status != "stopped" {
            return Err(format!(
                "Error: cannot remove background session \"{ref_}\": session is {} (stop it first)",
                session.status
            ));
        }
        let id = Uuid::parse_str(&session.id).map_err(|e| format!("invalid id: {e}"))?;
        let path = self.record_path(&id);
        fs::remove_file(&path).map_err(|e| format!("cannot remove background session: {e}"))?;
        Ok(())
    }
}

/// REQ-062 / FR-062-07: register a background session for `--bg` and print its short id
/// to stderr (keeping stdout machine-readable for `--print` output).
pub(crate) fn register_bg_session(name: Option<String>, agent: Option<String>) -> Result<(), String> {
    let store = BackgroundSessionStore::with_default_dir();
    let cwd = std::env::current_dir()
        .ok()
        .map(|p| p.to_string_lossy().into_owned());
    match store.create(name, cwd, agent.as_deref().unwrap_or("default")) {
        Ok(short_id) => {
            eprintln!("{short_id}");
            Ok(())
        }
        Err(e) => Err(e),
    }
}

fn now_unix() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}
