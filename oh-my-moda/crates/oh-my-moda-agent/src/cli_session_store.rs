use oh_my_moda_config::env;
use serde::{Deserialize, Serialize};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use uuid::Uuid;

use crate::session_task::task_from_cwd;
use crate::todo::TodoItem;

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
    /// 主會話代理名稱（`--agent` 或設定 `agent`），供 `--resume` 自動沿用（OQ-6）。
    #[serde(default)]
    pub agent: Option<String>,
    /// 代理的系統提示（OQ-6：原代理不在時沿用該會話原本的提示）。
    #[serde(default)]
    pub agent_prompt: Option<String>,
    /// 代理指定的模型（OQ-6：原代理不在時沿用該會話原本的模型）。
    #[serde(default)]
    pub agent_model: Option<String>,
    /// `agent_model` 所屬的自訂供應商 id；moda 的模型為 None（REQ-323 FR-323-28）。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub agent_provider: Option<String>,
    /// 該會話的待辦事項清單（REQ-241，NFR-241-01：儲存在會話狀態，非外部服務）。
    /// `None` 表示尚無待辦或清單為空；舊記錄讀取時缺欄位視為 None。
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

impl SessionStore {
    /// Directory used for session files.
    /// Override with the `OMMD_SESSIONS_DIR` environment variable (legacy `OMD_SESSIONS_DIR`
    /// honored with a warning); defaults to `~/.moda/sessions`.
    pub fn default_dir() -> PathBuf {
        if let Some(dir) = env::lookup_env("OMMD_SESSIONS_DIR") {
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

    /// Normalize a PR identifier to just the number.
    /// Accepts a PR number (e.g. "123") or a URL (e.g. "https://github.com/<owner>/<repo>/pull/123").
    /// Returns the number as a string, or an error if the input is not a valid PR identifier.
    pub fn normalize_pr(s: &str) -> Result<String, String> {
        // REL-v0.1.4：與 oh-my-moda-cli session::normalize_pr 一致——數字（可帶 #、前導零）或 http(s)://<host>/<owner>/<repo>/pull/<n>[/...]
        let t = s.trim();
        let digits = t.strip_prefix('#').unwrap_or(t);
        if !digits.is_empty() && digits.chars().all(|c| c.is_ascii_digit()) {
            if let Ok(n) = digits.parse::<u64>() {
                return Ok(n.to_string());
            }
        }
        if let Some(rest) = t.strip_prefix("https://").or_else(|| t.strip_prefix("http://")) {
            let parts: Vec<&str> = rest.split('/').collect();
            if parts.len() >= 5 && parts[..3].iter().all(|p| !p.is_empty()) && parts[3] == "pull" {
                if let Ok(n) = parts[4].parse::<u64>() {
                    return Ok(n.to_string());
                }
            }
        }
        Err(format!("invalid PR identifier: {}", s))
    }

    /// Path of the JSONL history file for a session.
    pub fn messages_path(&self, id: &Uuid) -> PathBuf {
        self.dir.join(format!("{}.messages.jsonl", id))
    }

    /// 唯讀讀取：不改 `runs`、不改 `last_used_unix`、不寫檔。
    /// 只為取得欄位內容（例如會話存留的代理）時使用；代表「使用此會話」的路徑請用 `load_existing`。
    pub fn read_existing(&self, id: &Uuid) -> Result<Option<SessionRecord>, SessionError> {
        let path = self.record_path(id);
        if !path.exists() {
            return Ok(None);
        }
        let raw = fs::read_to_string(&path).map_err(SessionError::Io)?;
        let record: SessionRecord = serde_json::from_str(&raw)
            .map_err(|e| SessionError::Io(io::Error::new(io::ErrorKind::InvalidData, e)))?;
        Ok(Some(record))
    }

    /// D-022: store `name` on the existing session record `id` (no-op when unchanged).
    pub fn set_name(&self, id: &Uuid, name: &str) -> Result<(), SessionError> {
        let invalid = |e: serde_json::Error| SessionError::Io(io::Error::new(io::ErrorKind::InvalidData, e));
        let path = self.record_path(id);
        let raw = std::fs::read_to_string(&path).map_err(SessionError::Io)?;
        let mut record: SessionRecord = serde_json::from_str(&raw).map_err(invalid)?;
        if record.name.as_deref() == Some(name) {
            return Ok(());
        }
        record.name = Some(name.to_string());
        atomic_write(&path, &serde_json::to_string_pretty(&record).map_err(invalid)?)
    }

    /// D-341: 紀錄的 `cwd` 是 `from` 時改成 `to`；沒有紀錄或目錄不同時不寫。
    pub fn rehome(&self, id: &Uuid, from: &Path, to: &Path) -> Result<(), SessionError> {
        let Some(mut record) = self.read_existing(id)? else {
            return Ok(());
        };
        if record.cwd.as_deref().map(Path::new) != Some(from) {
            return Ok(());
        }
        record.cwd = Some(to.to_string_lossy().into_owned());
        let invalid = |e: serde_json::Error| SessionError::Io(io::Error::new(io::ErrorKind::InvalidData, e));
        atomic_write(&self.record_path(id), &serde_json::to_string_pretty(&record).map_err(invalid)?)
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
                agent: None,
                agent_prompt: None,
                agent_model: None,
                agent_provider: None,
                todos: None,
            };
            let serialized = serde_json::to_string_pretty(&record)
                .map_err(|e| SessionError::Io(io::Error::new(io::ErrorKind::InvalidData, e)))?;
            atomic_write(&path, &serialized)?;
            Ok((record, true))
        }
    }

    /// Path of the JSON record for `id` (public for existence checks).
    pub fn record_path(&self, id: &Uuid) -> PathBuf {
        self.dir.join(format!("{}.json", id))
    }

    /// Check if a session record exists for the given UUID.
    pub fn record_exists(&self, id: &Uuid) -> bool {
        self.record_path(id).exists()
    }

    /// The legacy shared placeholder record (`00000000-0000-0000-0000-000000000001`)
    /// stays readable only through an explicit `--session-id` (backward
    /// compatibility, D-022). `--continue` must never resurrect it as the most
    /// recent session, otherwise a legacy placeholder is silently loaded instead
    /// of refusing with "no recent session to continue" (FR-010-10).
    pub const PLACEHOLDER_ID: &str = "00000000-0000-0000-0000-000000000001";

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

    pub fn find_by_name(&self, name: &str) -> Vec<SessionRecord> {
        self.list_sessions()
            .into_iter()
            .filter(|session| session.name.as_deref() == Some(name))
            .collect()
    }

    /// Find a session by its PR number.
    /// Returns the session record if found, or None if not found.
    /// Returns an error if there was an issue listing sessions.
    pub fn find_by_pr(&self, pr: &str) -> Result<Option<SessionRecord>, SessionError> {
        Ok(self.list_sessions()
            .into_iter()
            .find(|session| session.pr.as_deref() == Some(pr)))
    }

    pub fn parse_id(s: &str) -> Result<Uuid, SessionError> {
        match Uuid::parse_str(s) {
            Ok(uuid) => Ok(uuid),
            Err(_) => Err(SessionError::InvalidUuid(s.to_string())),
        }
    }
}

fn now_unix() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

/// Atomically write `contents` to `path`: write to a sibling temp file in the
/// same directory, then rename over the target. Readers therefore never observe
/// a truncated or partially-written file.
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
    let tmp = path.with_file_name(format!("{}.tmp-{}-{}", file_name, std::process::id(), nanos));
    fs::write(&tmp, contents).map_err(SessionError::Io)?;
    fs::rename(&tmp, path).map_err(SessionError::Io)?;
    Ok(())
}

#[cfg(test)]
mod tests;