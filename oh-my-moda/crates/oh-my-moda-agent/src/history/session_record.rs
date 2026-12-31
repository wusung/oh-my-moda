//! Recreating a session record that was deleted while the session runs
//! (REQ-069 FR-069-12 (e)).
//!
//! `ommd purge` deletes running sessions too. If the session then goes on, its
//! new transcript needs a record with `cwd`, or the next purge cannot find it.

use crate::cli_session_store::{atomic_write, SessionRecord, SessionStore};
use crate::session_task::task_from_cwd;
use std::fs;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};
use uuid::Uuid;

#[derive(Debug, Clone)]
pub struct RecordKeeper {
    path: PathBuf,
    record: SessionRecord,
}

impl RecordKeeper {
    /// Remember what identifies session `id`. Its name, PR and todos are left
    /// out: once purged, they must not be written back.
    pub fn new(store: &SessionStore, id: &Uuid) -> Self {
        let path = store.record_path(id);
        let stored = fs::read(&path).ok().and_then(|raw| serde_json::from_slice::<SessionRecord>(&raw).ok());
        let (created, cwd, task) = stored.map_or((None, None, None), |r| (Some(r.created_unix), r.cwd, r.task));
        let cwd = cwd.or_else(|| Some(std::env::current_dir().ok()?.to_string_lossy().into_owned()));
        let task = task.or_else(|| task_from_cwd(cwd.as_deref()?.as_ref()));
        let created_unix = created.unwrap_or_else(now_unix);
        let record = SessionRecord {
            id: id.to_string(),
            created_unix,
            last_used_unix: created_unix,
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
        Self { path, record }
    }

    /// Write the record again if it is gone. Best effort, like the transcript.
    pub(super) fn ensure(&self) {
        if self.path.try_exists().unwrap_or(true) {
            return;
        }
        let record = SessionRecord { last_used_unix: now_unix(), ..self.record.clone() };
        if let Ok(json) = serde_json::to_string_pretty(&record) {
            let _ = atomic_write(&self.path, &json);
        }
    }
}

fn now_unix() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs())
}

#[cfg(test)]
mod tests;
