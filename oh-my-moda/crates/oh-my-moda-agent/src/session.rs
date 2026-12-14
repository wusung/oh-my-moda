use crate::subagent::IsolationMode;
use crate::subagent::SubagentManager;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use uuid::Uuid;
use clap;

/// Represents a background session
#[derive(Debug, Clone)]
pub struct BackgroundSession {
    /// Unique identifier for the session
    pub id: Uuid,
    /// Optional name for the session
    pub name: Option<String>,
    /// Current status of the session
    pub status: SessionStatus,
    /// Associated subagent ID (if any)
    pub subagent_id: Option<Uuid>,
    /// Worktree path for worktree isolation
    pub worktree_path: Option<std::path::PathBuf>,
    /// Agent type for respawn
    pub agent_type: String,
    /// Isolation mode for respawn
    pub isolation: IsolationMode,
    /// Timestamp when session was created
    pub created_at: std::time::SystemTime,
    /// Timestamp when session was last accessed
    pub last_accessed: std::time::SystemTime,
    /// Whether the session is in teleport mode (used for --teleport flag)
    pub teleport_mode: bool,
}

/// Status of a background session
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SessionStatus {
    /// Session is idle and ready
    Idle,
    /// Session is currently processing
    Active,
    /// Session has been stopped
    Stopped,
    /// Session has been terminated
    Terminated,
}

impl std::fmt::Display for SessionStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            SessionStatus::Idle => write!(f, "idle"),
            SessionStatus::Active => write!(f, "active"),
            SessionStatus::Stopped => write!(f, "stopped"),
            SessionStatus::Terminated => write!(f, "terminated"),
        }
    }
}

/// Manager for background sessions
#[derive(Clone)]
pub struct SessionManager {
    /// Shared subagent manager
    pub subagent_manager: Arc<SubagentManager>,
    /// Background sessions
    pub sessions: Arc<Mutex<HashMap<Uuid, BackgroundSession>>>,
}

impl SessionManager {
    /// Create a new SessionManager
    pub fn new(subagent_manager: Arc<SubagentManager>) -> Self {
        Self {
            subagent_manager,
            sessions: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    /// Get the most recent session (by last_accessed time) that is idle or active
    pub fn get_most_recent_session(&self) -> Option<BackgroundSession> {
        let sessions = self.sessions.lock().map_err(|_| "lock poisoned").ok()?;
        sessions.values()
            .filter(|s| matches!(s.status, SessionStatus::Idle | SessionStatus::Active))
            .max_by_key(|s| s.last_accessed)
            .cloned()
    }

    /// Create a new background session
    pub fn create_session(&self,
                         name: Option<String>,
                         agent_type: &str,
                         isolation: Option<IsolationMode>) -> Result<Uuid, Box<dyn std::error::Error>> {
        let id = Uuid::new_v4();

        // Create a subagent for this session
        let subagent_id = self.subagent_manager.create_subagent(agent_type, isolation)?;

        let session = BackgroundSession {
            id,
            name,
            status: SessionStatus::Idle,
            subagent_id: Some(subagent_id),
            worktree_path: None, // Would be set when worktree is created
            agent_type: agent_type.to_string(),
            isolation: isolation.unwrap_or(IsolationMode::None),
            created_at: std::time::SystemTime::now(),
            last_accessed: std::time::SystemTime::now(),
            teleport_mode: false,
        };

        let mut sessions = self.sessions.lock().map_err(|_| "lock poisoned")?;
        sessions.insert(id, session);

        Ok(id)
    }

    /// List all background sessions
    pub fn list_sessions(&self) -> Vec<BackgroundSession> {
        match self.sessions.lock() {
            Ok(guard) => guard.values().cloned().collect(),
            Err(_) => Vec::new(),
        }
    }

    /// Get a specific session by ID
    pub fn get_session(&self, id: &Uuid) -> Option<BackgroundSession> {
        match self.sessions.lock() {
            Ok(guard) => guard.get(id).cloned(),
            Err(_) => None,
        }
    }

    /// Attach to a background session (make it active)
    pub fn attach_session(&self, id: &Uuid) -> Result<(), Box<dyn std::error::Error>> {
        let mut sessions = self.sessions.lock().map_err(|_| "lock poisoned")?;
        if let Some(session) = sessions.get_mut(id) {
            session.status = SessionStatus::Active;
            session.last_accessed = std::time::SystemTime::now();
            Ok(())
        } else {
            Err(format!("Session not found: {}", id).into())
        }
    }

    /// Get logs for a background session
    pub fn get_session_logs(&self, id: &Uuid) -> Result<String, Box<dyn std::error::Error>> {
        let session = self.get_session(id)
            .ok_or_else(|| format!("Session not found: {}", id))?;

        // In a real implementation, we would get the actual logs from the subagent
        // For now, we'll return a placeholder
        Ok(format!("Logs for session {} (agent type: {})", id, session.agent_type))
    }

    /// Stop a background session
    pub fn stop_session(&self, id: &Uuid) -> Result<(), Box<dyn std::error::Error>> {
        let mut sessions = self.sessions.lock().map_err(|_| "lock poisoned")?;
        if let Some(session) = sessions.get_mut(id) {
            session.status = SessionStatus::Stopped;
            session.last_accessed = std::time::SystemTime::now();

            // Also stop the associated subagent if it exists
            if let Some(subagent_id) = session.subagent_id {
                let _ = self.subagent_manager.terminate_subagent(&subagent_id);
            }

            Ok(())
        } else {
            Err(format!("Session not found: {}", id).into())
        }
    }

    /// Kill a background session (forceful stop)
    pub fn kill_session(&self, id: &Uuid) -> Result<(), Box<dyn std::error::Error>> {
        // For now, same as stop
        self.stop_session(id)
    }

    /// Remove a background session and its associated resources
    pub fn remove_session(&self, id: &Uuid) -> Result<(), Box<dyn std::error::Error>> {
        let mut sessions = self.sessions.lock().map_err(|_| "lock poisoned")?;
        if let Some(session) = sessions.get(id) {
            // Clean up associated subagent
            if let Some(subagent_id) = session.subagent_id {
                let _ = self.subagent_manager.terminate_subagent(&subagent_id);
            }

            // In a real implementation, we would also clean up worktree here
            sessions.remove(id);
            Ok(())
        } else {
            Err(format!("Session not found: {}", id).into())
        }
    }

    /// Respawn all background sessions
    pub fn respawn_all_sessions(&self) -> Result<usize, Box<dyn std::error::Error>> {
        let sessions = self.sessions.lock().map_err(|_| "lock poisoned")?;
        let mut count = 0;

        for session in sessions.values() {
            // Only respawn sessions that were previously active or stopped
            if matches!(session.status, SessionStatus::Stopped | SessionStatus::Idle) {
                // Create a new session with the same configuration
                let _ = self.create_session(
                    session.name.clone(),
                    &session.agent_type,
                    Some(session.isolation)
                )?;
                count += 1;
            }
        }

        Ok(count)
    }

    /// Respawn a specific background session
    pub fn respawn_session(&self, id: &Uuid) -> Result<(), Box<dyn std::error::Error>> {
        let session = self.get_session(id)
            .ok_or_else(|| format!("Session not found: {}", id))?;

        // Create a new session with the same configuration
        let _ = self.create_session(
            session.name.clone(),
            &session.agent_type,
            Some(session.isolation)
        )?;

        // Remove the old session
        let _ = self.remove_session(id);

        Ok(())
    }

    /// Respawn a single background session: the most recently accessed session
    /// that is stopped or terminated. The old session is replaced by the new one.
    pub fn respawn_one_session(&self) -> Result<(), Box<dyn std::error::Error>> {
        let session = self
            .sessions
            .lock()
            .map_err(|_| "lock poisoned")?
            .values()
            .filter(|s| matches!(s.status, SessionStatus::Stopped | SessionStatus::Terminated))
            .max_by_key(|s| s.last_accessed)
            .cloned();

        let Some(session) = session else {
            return Err("No stopped or terminated background session to respawn".into());
        };

        self.respawn_session(&session.id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use oh_my_moda_config::settings::Settings;
    use std::sync::Arc;

    #[test]
    fn test_session_creation() {
        let settings = Settings::default();
        let subagent_manager = Arc::new(SubagentManager::new(settings));
        let manager = SessionManager::new(subagent_manager);
        let id = manager.create_session(
            Some("test-session".to_string()),
            "default",
            None
        ).unwrap();

        let session = manager.get_session(&id).unwrap();
        assert_eq!(session.name, Some("test-session".to_string()));
        assert_eq!(session.agent_type, "default");
        assert_eq!(session.status, SessionStatus::Idle);
    }

    #[test]
    fn test_session_listing() {
        let settings = Settings::default();
        let subagent_manager = Arc::new(SubagentManager::new(settings));
        let manager = SessionManager::new(subagent_manager);
        let _ = manager.create_session(Some("session1".to_string()), "default", None).unwrap();
        let _ = manager.create_session(Some("session2".to_string()), "default", None).unwrap();

        let sessions = manager.list_sessions();
        assert_eq!(sessions.len(), 2);
    }

    #[test]
    fn test_session_attach() {
        let settings = Settings::default();
        let subagent_manager = Arc::new(SubagentManager::new(settings));
        let manager = SessionManager::new(subagent_manager);
        let id = manager.create_session(None, "default", None).unwrap();

        let result = manager.attach_session(&id);
        assert!(result.is_ok());

        let session = manager.get_session(&id).unwrap();
        assert_eq!(session.status, SessionStatus::Active);
    }

    #[test]
    fn test_session_stop() {
        let settings = Settings::default();
        let subagent_manager = Arc::new(SubagentManager::new(settings));
        let manager = SessionManager::new(subagent_manager);
        let id = manager.create_session(None, "default", None).unwrap();

        let result = manager.stop_session(&id);
        assert!(result.is_ok());

        let session = manager.get_session(&id).unwrap();
        assert_eq!(session.status, SessionStatus::Stopped);
    }

    #[test]
    fn test_session_remove() {
        let settings = Settings::default();
        let subagent_manager = Arc::new(SubagentManager::new(settings));
        let manager = SessionManager::new(subagent_manager);
        let id = manager.create_session(None, "default", None).unwrap();

        let result = manager.remove_session(&id);
        assert!(result.is_ok());

        let session = manager.get_session(&id);
        assert!(session.is_none());
    }
}

/// Commands for session management.
#[derive(Debug, clap::Subcommand)]
pub enum SessionCommands {
    /// List all background sessions
    List,
    /// Attach to a background session
    Attach {
        /// UUID or name of the session to attach to
        id: String,
    },
    /// Get logs for a background session
    Logs {
        /// UUID or name of the session
        id: String,
    },
    /// Stop a background session
    Stop {
        /// UUID or name of the session to stop
        id: String,
    },
    /// Kill a background session (alias for stop)
    Kill {
        /// UUID or name of the session to kill
        id: String,
    },
    /// Remove a background session completely
    Rm {
        /// UUID or name of the session to remove
        id: String,
    },
    /// Respawn a background session; if id is omitted, respawn the most recent session
    Respawn {
        /// UUID or name of the session to respawn; if omitted, respawns the most recent session
        id: Option<String>,
    },
    /// Respawn a single background session (the most recent stopped or terminated one)
    RespawnOne,
    /// Create a new background session and return its session ID
    Create {
        /// Optional display name for the session
        name: Option<String>,
    },
}
