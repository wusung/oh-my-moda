use serde::{Deserialize, Serialize};
use std::fs;
use std::io;
use std::path::PathBuf;
use uuid::Uuid;

/// On-disk representation of a stored session (one JSON file per session).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionRecord {
    /// Session UUID (v4).
    pub id: String,
    /// Unix epoch seconds when the session was created.
    pub created_unix: u64,
    /// Unix epoch seconds when the session was last used.
    pub last_used_unix: u64,
    /// Number of times this session has been resolved via --session-id.
    pub runs: u64,
}

/// Errors surfaced while resolving a session.
#[derive(Debug)]
pub enum SessionError {
    /// The provided --session-id value is not a valid UUID.
    InvalidUuid(String),
    /// Filesystem / serialization failure.
    Io(io::Error),
}

impl std::fmt::Display for SessionError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            SessionError::InvalidUuid(raw) => {
                write!(f, "invalid session id '{}': expected a UUID (e.g. 123e4567-e89b-12d3-a456-426655440000)", raw)
            }
            SessionError::Io(e) => write!(f, "session store error: {}", e),
        }
    }
}

impl std::error::Error for SessionError {}

/// File-based session store. One JSON file per session, named `<uuid>.json`.
pub struct SessionStore {
    dir: PathBuf,
}

fn now_unix() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

impl SessionStore {
    /// Directory used for session files.
    /// Override with the `OMD_SESSIONS_DIR` environment variable; defaults to `~/.moda/sessions`.
    pub fn default_dir() -> PathBuf {
        if let Ok(dir) = std::env::var("OMD_SESSIONS_DIR") {
            if !dir.is_empty() {
                return PathBuf::from(dir);
            }
        }
        dirs::home_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join(".moda")
            .join("sessions")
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

    /// Parse `raw` as a UUID, returning a validation error otherwise.
    pub fn parse_id(raw: &str) -> Result<Uuid, SessionError> {
        Uuid::parse_str(raw.trim()).map_err(|_| SessionError::InvalidUuid(raw.to_string()))
    }

    /// Load the session with `id`, or create a fresh record when it does not exist.
    /// Existing sessions are marked as used (runs += 1, last_used_unix updated).
    /// Returns (record, created_flag).
    pub fn load_or_create(&self, id: Uuid) -> Result<(SessionRecord, bool), SessionError> {
        fs::create_dir_all(&self.dir).map_err(SessionError::Io)?;
        let path = self.record_path(&id);
        let now = now_unix();

        if path.exists() {
            let raw = fs::read_to_string(&path).map_err(SessionError::Io)?;
            let mut record: SessionRecord = serde_json::from_str(&raw)
                .map_err(|e| SessionError::Io(io::Error::new(io::ErrorKind::InvalidData, e)))?;
            record.runs = record.runs.saturating_add(1);
            record.last_used_unix = now;
            let serialized = serde_json::to_string_pretty(&record)
                .map_err(|e| SessionError::Io(io::Error::new(io::ErrorKind::InvalidData, e)))?;
            fs::write(&path, serialized).map_err(SessionError::Io)?;
            Ok((record, false))
        } else {
            let record = SessionRecord {
                id: id.to_string(),
                created_unix: now,
                last_used_unix: now,
                runs: 1,
            };
            let serialized = serde_json::to_string_pretty(&record)
                .map_err(|e| SessionError::Io(io::Error::new(io::ErrorKind::InvalidData, e)))?;
            fs::write(&path, serialized).map_err(SessionError::Io)?;
            Ok((record, true))
        }
    }
}
