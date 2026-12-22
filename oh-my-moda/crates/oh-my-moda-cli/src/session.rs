use oh_my_moda_config::env;
use oh_my_moda_agent::todo::TodoItem;
use oh_my_moda_agent::session_task::{task_compatible, task_from_cwd};
use serde::{Deserialize, Serialize};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use uuid::Uuid;

pub mod retention;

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
    /// Optional PR identifier (canonical form: "123" or "https://github.com/<owner>/<repo>/pull/123").
    #[serde(default)]
    pub pr: Option<String>,
    /// Optional display name for the session.
    #[serde(default)]
    pub name: Option<String>,
    /// Working directory the session was created in (used by `--continue`).
    /// `None` for records written before this field existed; such sessions are
    /// never selected by `--continue` (cwd isolation is fail-closed).
    #[serde(default)]
    pub cwd: Option<String>,
    /// Task derived from the creation-time working directory (worktree dir name).
    /// `None` for records written before this field existed; such sessions are
    /// never reused across a different task (fail-closed).
    #[serde(default)]
    pub task: Option<String>,
    /// 該會話的待辦事項清單（REQ-241，NFR-241-01：會話狀態，非外部服務）。
    /// CLI 讀寫同一份會話記錄，故需與 agent 端的 SessionRecord 欄位對齊，
    /// 避免 CLI 端重新序列化時靜默丟棄 todos。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub todos: Option<Vec<TodoItem>>,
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
                write!(
                    f,
                    "invalid session id '{}': expected a UUID (e.g. 123e4567-e89b-12d3-a456-426655440000)",
                    raw
                )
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

/// Atomically write `contents` to `path`: write to a sibling temp file in the
/// same directory, then rename over the target. Readers therefore never observe
/// a truncated or partially-written file.
/// Exposed crate-public for the `ommd` binary (main.rs) to persist session records.
pub fn atomic_write(path: &std::path::Path, contents: &str) -> Result<(), SessionError> {
    let file_name = path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("session.json")
        .to_string();
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let tmp = path.with_file_name(format!(
        "{}.tmp-{}-{}",
        file_name,
        std::process::id(),
        nanos
    ));
    fs::write(&tmp, contents).map_err(SessionError::Io)?;
    fs::rename(&tmp, path).map_err(SessionError::Io)?;
    Ok(())
}

impl SessionStore {
    pub fn set_pr(&self, id: &Uuid, pr: &str) -> Result<(), SessionError> {
        env::ensure_dir_700(&self.dir).map_err(SessionError::Io)?;
        let path = self.record_path(id);
        let raw = fs::read_to_string(&path).map_err(SessionError::Io)?;
        let mut record: SessionRecord = serde_json::from_str(&raw)
            .map_err(|e| SessionError::Io(io::Error::new(io::ErrorKind::InvalidData, e)))?;
        record.pr = Some(pr.to_string());
        let serialized = serde_json::to_string_pretty(&record)
            .map_err(|e| SessionError::Io(io::Error::new(io::ErrorKind::InvalidData, e)))?;
        atomic_write(&path, &serialized)?;
        Ok(())
    }

    /// Normalize a raw PR identifier into a canonical form.
    /// Returns the canonical form ("123") on success, or an error message.
    pub fn normalize_pr(raw: &str) -> Result<String, String> {
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            return Err("PR identifier cannot be empty".to_string());
        }
        // Case 1: pure numeric (with optional leading '#')
        if let Some(num_str) = trimmed.strip_prefix('#') {
            if num_str.chars().all(|c| c.is_ascii_digit()) {
                if let Ok(num) = num_str.parse::<u64>() {
                    return Ok(num.to_string());
                }
            }
        } else if trimmed.chars().all(|c| c.is_ascii_digit()) {
            if let Ok(num) = trimmed.parse::<u64>() {
                return Ok(num.to_string());
            }
        }
        // Case 2: URL
        let url_re =
            regex::Regex::new(r"^https?://[^/]+/[^/]+/[^/]+/pull/([0-9]+)(/.*)?$").unwrap();
        if let Some(caps) = url_re.captures(trimmed) {
            return Ok(caps.get(1).unwrap().as_str().to_string());
        }
        // Case 3: invalid
        Err(format!(
            "invalid PR identifier '{}' (expected a PR number like 123, or a URL like https://github.com/<owner>/<repo>/pull/123)",
            raw
        ))
    }

    /// Find the most recently used session tagged with the given canonical PR identifier.
    /// Returns Ok(None) if no session is found, or Err on filesystem/parsing errors.
    pub fn find_by_pr(&self, canonical: &str) -> Result<Option<SessionRecord>, SessionError> {
        let mut candidates = Vec::new();

        // Ensure the directory exists
        if !self.dir.exists() {
            return Ok(None);
        }

        for entry in fs::read_dir(&self.dir).map_err(SessionError::Io)? {
            let entry = entry.map_err(SessionError::Io)?;
            let path = entry.path();
            if path.extension().map_or(false, |ext| ext == "json") {
                let raw = match fs::read_to_string(&path) {
                    Ok(r) => r,
                    Err(_) => continue, // Skip unreadable files
                };
                let record: SessionRecord = match serde_json::from_str(&raw) {
                    Ok(r) => r,
                    Err(_) => continue, // Skip unparseable files
                };
                if let Some(pr) = &record.pr {
                    if let Ok(normalized) = Self::normalize_pr(pr) {
                        if normalized == canonical {
                            candidates.push(record);
                        }
                    }
                }
            }
        }

        // Return the most recently used candidate
        Ok(candidates.into_iter().max_by_key(|r| r.last_used_unix))
    }
}

fn now_unix() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

impl SessionStore {
    /// Directory used for session files.
    /// Override with the `OMMD_SESSIONS_DIR` environment variable (legacy `OMD_SESSIONS_DIR`
    /// honored with a warning); defaults to `~/.moda/sessions`.
    pub fn default_dir() -> PathBuf {
        if let Some(dir) = oh_my_moda_config::env::lookup_env("OMMD_SESSIONS_DIR") {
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

    /// Path of the JSONL history file for a session.
    pub fn messages_path(&self, id: &Uuid) -> PathBuf {
        self.dir.join(format!("{}.messages.jsonl", id))
    }

    /// Load the session with `id`, marking it used. Returns `Ok(None)` when it does not exist.
    pub fn load_existing(&self, id: &Uuid) -> Result<Option<SessionRecord>, SessionError> {
        env::ensure_dir_700(&self.dir).map_err(SessionError::Io)?;
        let path = self.record_path(id);
        if !path.exists() {
            return Ok(None);
        }
        let raw = fs::read_to_string(&path).map_err(SessionError::Io)?;
        let mut record: SessionRecord = serde_json::from_str(&raw)
            .map_err(|e| SessionError::Io(io::Error::new(io::ErrorKind::InvalidData, e)))?;
        let now = now_unix();
        record.runs = record.runs.saturating_add(1);
        record.last_used_unix = now;
        let serialized = serde_json::to_string_pretty(&record)
            .map_err(|e| SessionError::Io(io::Error::new(io::ErrorKind::InvalidData, e)))?;
        atomic_write(&path, &serialized)?;
        Ok(Some(record))
    }

    /// Path of the JSON record for `id` (public for existence checks).
    pub fn record_exists(&self, id: &Uuid) -> bool {
        self.record_path(id).exists()
    }

    /// List all sessions, sorted by (last_used_unix, created_unix) descending.
    /// Unreadable/unparseable records are skipped.
    pub fn list_sessions(&self) -> Vec<SessionRecord> {
        let mut out = Vec::new();
        if !self.dir.exists() {
            return out;
        }
        if let Ok(entries) = fs::read_dir(&self.dir) {
            for entry in entries.flatten() {
                let path = entry.path();
                if path.extension().map(|e| e == "json").unwrap_or(false) {
                    if let Ok(raw) = fs::read_to_string(&path) {
                        if let Ok(record) = serde_json::from_str::<SessionRecord>(&raw) {
                            out.push(record);
                        }
                    }
                }
            }
        }
        out.sort_by(|a, b| {
            b.last_used_unix
                .cmp(&a.last_used_unix)
                .then(b.created_unix.cmp(&a.created_unix))
        });
        out
    }

    /// Find sessions whose display name exactly matches `name`.
    pub fn find_by_name(&self, name: &str) -> Vec<SessionRecord> {
        self.list_sessions()
            .into_iter()
            .filter(|r| r.name.as_deref() == Some(name))
            .collect()
    }

    /// Most recently used session created for `cwd` (cwd recorded at creation time).
    pub fn most_recent_for_cwd(&self, cwd: &str) -> Option<SessionRecord> {
        let cwd_task = task_from_cwd(Path::new(cwd));
        self.list_sessions()
            .into_iter()
            .find(|r| {
                r.cwd.as_deref() == Some(cwd) && task_compatible(&r.task, &cwd_task)
            })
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
        env::ensure_dir_700(&self.dir).map_err(SessionError::Io)?;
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
            atomic_write(&path, &serialized)?;
            Ok((record, false))
        } else {
            let cwd = std::env::current_dir()
                .ok()
                .map(|p| p.to_string_lossy().into_owned());
            let task = cwd
                .as_deref()
                .and_then(|c| task_from_cwd(Path::new(c)));
            let record = SessionRecord {
                id: id.to_string(),
                created_unix: now,
                last_used_unix: now,
                runs: 1,
                pr: None,
                name: None,
                cwd,
                task,
                todos: None,
            };
            let serialized = serde_json::to_string_pretty(&record)
                .map_err(|e| SessionError::Io(io::Error::new(io::ErrorKind::InvalidData, e)))?;
            atomic_write(&path, &serialized)?;
            Ok((record, true))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::tempdir;

    #[test]
    fn normalize_pr_numeric() {
        assert_eq!(SessionStore::normalize_pr("123").unwrap(), "123");
        assert_eq!(SessionStore::normalize_pr("#123").unwrap(), "123");
        assert_eq!(SessionStore::normalize_pr("007").unwrap(), "7");
        assert_eq!(SessionStore::normalize_pr(" 00123 ").unwrap(), "123");
    }

    #[test]
    fn normalize_pr_url() {
        assert_eq!(
            SessionStore::normalize_pr("https://github.com/foo/bar/pull/123").unwrap(),
            "123"
        );
        assert_eq!(
            SessionStore::normalize_pr("http://gitlab.example.com/a/b/pull/42").unwrap(),
            "42"
        );
        assert_eq!(
            SessionStore::normalize_pr("https://github.com/foo/bar/pull/123/files").unwrap(),
            "123"
        );
    }

    #[test]
    fn normalize_pr_invalid() {
        assert!(SessionStore::normalize_pr("notapr").is_err());
        assert!(SessionStore::normalize_pr("").is_err());
        assert!(SessionStore::normalize_pr("pull/abc").is_err());
        assert!(SessionStore::normalize_pr("https://github.com/foo/bar/pull/abc").is_err());
        assert!(SessionStore::normalize_pr("https://github.com/foo/bar/123").is_err());
    }

    #[test]
    fn find_by_pr_roundtrip() {
        let dir = tempdir().unwrap();
        let store = SessionStore::new(dir.path().to_path_buf());
        let id = Uuid::new_v4();
        let _ = store.load_or_create(id).unwrap();
        // Tag the session with PR 123 (as the --pr flag would)
        store.set_pr(&id, "123").unwrap();

        let found = store
            .find_by_pr("123")
            .unwrap()
            .expect("should find session");
        assert_eq!(found.id, id.to_string());
        assert_eq!(found.pr.as_deref(), Some("123"));
    }

    #[test]
    fn find_by_pr_returns_none_when_untagged() {
        let dir = tempdir().unwrap();
        let store = SessionStore::new(dir.path().to_path_buf());
        let id = Uuid::new_v4();
        let _ = store.load_or_create(id).unwrap();
        assert!(store.find_by_pr("123").unwrap().is_none());
    }

    #[test]
    fn find_by_pr_picks_most_recent() {
        let dir = tempdir().unwrap();
        let store = SessionStore::new(dir.path().to_path_buf());

        let older = Uuid::new_v4();
        let _ = store.load_or_create(older).unwrap();
        store.set_pr(&older, "123").unwrap();

        // Ensure the newer session records a strictly larger last_used_unix.
        std::thread::sleep(std::time::Duration::from_secs(1));
        let newer = Uuid::new_v4();
        let _ = store.load_or_create(newer).unwrap();
        store.set_pr(&newer, "123").unwrap();

        let found = store
            .find_by_pr("123")
            .unwrap()
            .expect("should find session");
        assert_eq!(found.id, newer.to_string());
    }

    #[test]
    fn find_by_pr_skips_malformed_files() {
        let dir = tempdir().unwrap();
        fs::create_dir_all(dir.path()).unwrap();
        fs::write(dir.path().join("garbage.json"), b"{not json").unwrap();
        let store = SessionStore::new(dir.path().to_path_buf());
        assert!(store.find_by_pr("123").unwrap().is_none());
    }

    #[test]
    fn find_by_pr_matches_url_stored_tag() {
        let dir = tempdir().unwrap();
        let store = SessionStore::new(dir.path().to_path_buf());
        let id = Uuid::new_v4();
        let _ = store.load_or_create(id).unwrap();
        // Simulate a session tagged with a full URL (normalize-on-read must canonicalize).
        store
            .set_pr(&id, "https://github.com/foo/bar/pull/123")
            .unwrap();
        let found = store
            .find_by_pr("123")
            .unwrap()
            .expect("should match by canonical number");
        assert_eq!(found.id, id.to_string());
    }
}
