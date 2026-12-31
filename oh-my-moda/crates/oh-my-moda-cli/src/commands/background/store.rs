use crate::*;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;
use uuid::Uuid;

/// On-disk record of a background session (one JSON file per session).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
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
    /// Pid of the supervisor process (the daemonized `ommd --bg`).
    #[serde(default)]
    pub pid: Option<i32>,
    /// Kernel start time of `pid` (Linux `/proc/<pid>/stat` starttime); detects pid reuse (D-071).
    #[serde(default)]
    pub pid_start: Option<u64>,
    /// Process group of the supervisor and its worker; `stop` signals the whole group.
    #[serde(default)]
    pub pgid: Option<i32>,
    /// File receiving the session's terminal output (`logs` prints it).
    #[serde(default)]
    pub log_path: Option<String>,
    /// Unix Domain Socket endpoint for `attach` to connect to this session
    /// (REQ-036 FR-036-20: user directory, 0600, no network port).
    #[serde(default)]
    pub ipc_path: Option<String>,
    /// Conversation (session store) UUID the worker persists to; `attach` resumes it.
    #[serde(default)]
    pub conversation_id: Option<String>,
    /// Arguments the session was started with (without argv[0]); `respawn` reuses them.
    #[serde(default)]
    pub argv: Vec<String>,
    /// Worker exit code once the session has exited.
    #[serde(default)]
    pub exit_code: Option<i32>,
    /// 啟動或上次詢問時的資料夾信任結果；升級前建立的紀錄沒有此欄位，視為未信任（D-114）。
    #[serde(default)]
    pub trust: Option<super::trust::TrustRecord>,
    /// 以 `--worktree` 啟動時建立的 worktree；背景行程與 `respawn` 沿用它（D-248）。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub worktree: Option<oh_my_moda_agent::tool::worktree_access::state::WorktreeState>,
}

impl BackgroundSessionRecord {
    /// Status with liveness applied: a "running" record whose process is gone
    /// (or whose pid now belongs to another process) is "exited".
    pub fn live_status(&self) -> String {
        match self.pid {
            Some(_) if self.status == "running" && !self.is_alive() => "exited".to_string(),
            _ => self.status.clone(),
        }
    }

    /// True when the session's recorded process is still alive (identity checked).
    pub fn is_alive(&self) -> bool {
        self.pid
            .map_or(false, |pid| super::identity::same_process(pid, self.pid_start))
    }

    /// True when the session is waiting for user input (idle or waiting for permission).
    pub fn is_waiting_input(&self) -> bool {
        matches!(self.status.as_str(), "idle" | "waiting")
    }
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
    /// 由另一個 ommd 為某份紀錄啟動時，使用它的目錄。
    pub fn default_dir() -> PathBuf {
        if let Some(dir) = super::trust::linked_store() {
            return dir.to_path_buf();
        }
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

    pub(super) fn dir(&self) -> &std::path::Path {
        &self.dir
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
        self.create_record(name, cwd, agent_type, Vec::new()).map(|r| r.short_id)
    }

    /// Create and persist a new background session record (status "running").
    pub fn create_record(
        &self,
        name: Option<String>,
        cwd: Option<String>,
        agent_type: &str,
        argv: Vec<String>,
    ) -> Result<BackgroundSessionRecord, String> {
        let id = Uuid::new_v4();
        let record = BackgroundSessionRecord {
            id: id.to_string(),
            short_id: Self::short_id(&id),
            name,
            status: "running".to_string(),
            created_unix: now_unix(),
            cwd,
            agent_type: agent_type.to_string(),
            log_path: Some(self.dir.join(format!("{id}.log")).to_string_lossy().into_owned()),
            argv,
            ..Default::default()
        };
        self.save(&record)?;
        Ok(record)
    }

    /// Write `record` to its JSON file (creating the store directory 0700).
    pub fn save(&self, record: &BackgroundSessionRecord) -> Result<(), String> {
        oh_my_moda_config::env::ensure_dir_700(&self.dir)
            .map_err(|e| format!("cannot create background session dir: {e}"))?;
        let id = Uuid::parse_str(&record.id).map_err(|e| format!("invalid id: {e}"))?;
        let serialized = serde_json::to_string_pretty(record)
            .map_err(|e| format!("cannot serialize background session: {e}"))?;
        oh_my_moda_agent::cli_session_store::atomic_write(&self.record_path(&id), &serialized)
            .map_err(|e| format!("cannot write background session: {e}"))
    }

    /// Resolve `ref_` or return the machine-parsable not-found error (NFR-062-03).
    pub fn find_or_err(&self, ref_: &str) -> Result<BackgroundSessionRecord, String> {
        self.find(ref_)
            .ok_or_else(|| format!("Error: background session \"{ref_}\" not found"))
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

    pub(crate) fn get(&self, id: &Uuid) -> Option<BackgroundSessionRecord> {
        let path = self.record_path(id);
        fs::read_to_string(&path)
            .ok()
            .and_then(|raw| serde_json::from_str::<BackgroundSessionRecord>(&raw).ok())
    }

    /// Set the status of the session identified by `ref_`.
    pub fn set_status(&self, ref_: &str, status: &str) -> Result<(), String> {
        let mut record = self.find_or_err(ref_)?;
        record.status = status.to_string();
        self.save(&record)
    }

    /// Remove the session identified by `ref_` and its log. Refused while its
    /// process is still running (stopped and exited sessions can be removed).
    pub fn remove(&self, ref_: &str) -> Result<BackgroundSessionRecord, String> {
        let session = self.find_or_err(ref_)?;
        let status = session.live_status();
        if status == "running" {
            return Err(format!(
                "Error: cannot remove background session \"{ref_}\": session is {status} (stop it first)"
            ));
        }
        let id = Uuid::parse_str(&session.id).map_err(|e| format!("invalid id: {e}"))?;
        // 先留下短 ID → 對話對照，避免刪除紀錄後 `--resume <短 ID>` 找不到對話（AC-062-04）。
        self.note_removed(&session)?;
        fs::remove_file(self.record_path(&id))
            .map_err(|e| format!("cannot remove background session: {e}"))?;
        if let Some(log) = session.log_path.as_deref() {
            let _ = fs::remove_file(log);
        }
        Ok(session)
    }

    /// Keep `short_id` → conversation mapping for a removed session under `removed/`.
    fn note_removed(&self, session: &BackgroundSessionRecord) -> Result<(), String> {
        let Some(conversation) = session.conversation_id.as_deref() else {
            return Ok(());
        };
        let dir = self.dir.join("removed");
        oh_my_moda_config::env::ensure_dir_700(&dir)
            .map_err(|e| format!("cannot create removed session dir: {e}"))?;
        let body = serde_json::json!({ "short_id": session.short_id, "conversation_id": conversation }).to_string();
        oh_my_moda_agent::cli_session_store::atomic_write(&dir.join(format!("{}.json", session.short_id)), &body)
            .map_err(|e| format!("cannot write removed session: {e}"))
    }

    /// Conversation UUID behind a short id (prefix of a live record, else exact id of a removed one).
    pub fn conversation_for_short_id(&self, short: &str) -> Option<Uuid> {
        let short = short.trim();
        if short.is_empty() {
            return None;
        }
        let live = self
            .list()
            .into_iter()
            .filter(|r| r.short_id.starts_with(short))
            .find_map(|r| r.conversation_id);
        let conversation = live.or_else(|| {
            // 檔名由使用者輸入組成：只接受 8 位十六進位短 ID，避免路徑跳脫。
            if short.len() != 8 || !short.bytes().all(|b| b.is_ascii_hexdigit()) {
                return None;
            }
            let raw = fs::read_to_string(self.dir.join("removed").join(format!("{short}.json"))).ok()?;
            let value: serde_json::Value = serde_json::from_str(&raw).ok()?;
            value.get("conversation_id")?.as_str().map(str::to_string)
        })?;
        Uuid::parse_str(&conversation).ok()
    }
}

/// Worker side of `--bg`: record the conversation UUID this worker persists to,
/// so `attach` can resume it. No-op outside a background worker.
pub(crate) fn note_worker_conversation(conversation: Option<Uuid>) {
    let (Some(record_id), Some(conversation)) =
        (super::trust::link(super::trust::LinkKind::Worker), conversation)
    else {
        return;
    };
    let store = BackgroundSessionStore::with_default_dir();
    if let Some(mut record) = Uuid::parse_str(record_id).ok().and_then(|id| store.get(&id)) {
        record.conversation_id = Some(conversation.to_string());
        let _ = store.save(&record);
    }
}

fn now_unix() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}
