use oh_my_moda_agent::session::{SessionManager, SessionStatus};
use oh_my_moda_agent::subagent::SubagentManager;
use oh_my_moda_config::settings::Settings;
use std::sync::Arc;
use uuid::Uuid;

fn new_manager() -> SessionManager {
    let settings = Settings::default();
    let subagent_manager = Arc::new(SubagentManager::new(settings));
    SessionManager::new(subagent_manager)
}

#[test]
fn create_and_list_sessions() {
    let manager = new_manager();
    assert!(manager.list_sessions().is_empty());

    let id1 = manager
        .create_session(Some("alpha".to_string()), "default", None)
        .unwrap();
    let id2 = manager.create_session(None, "default", None).unwrap();
    assert_ne!(id1, id2);

    let sessions = manager.list_sessions();
    assert_eq!(sessions.len(), 2);
    assert!(sessions
        .iter()
        .any(|s| s.id == id1 && s.name.as_deref() == Some("alpha")));
    assert!(sessions
        .iter()
        .any(|s| s.id == id2 && s.status == SessionStatus::Idle));
}

#[test]
fn attach_logs_and_stop() {
    let manager = new_manager();
    let id = manager
        .create_session(Some("attach-me".to_string()), "default", None)
        .unwrap();

    assert!(manager.attach_session(&id).is_ok());
    assert_eq!(
        manager.get_session(&id).unwrap().status,
        SessionStatus::Active
    );

    let logs = manager.get_session_logs(&id).unwrap();
    assert!(logs.contains(&id.to_string()));

    assert!(manager.stop_session(&id).is_ok());
    assert_eq!(
        manager.get_session(&id).unwrap().status,
        SessionStatus::Stopped
    );
}

#[test]
fn errors_for_missing_session() {
    let manager = new_manager();
    let missing = Uuid::nil();

    assert!(manager.get_session(&missing).is_none());
    assert!(manager.attach_session(&missing).is_err());
    assert!(manager.get_session_logs(&missing).is_err());
    assert!(manager.stop_session(&missing).is_err());
    assert!(manager.kill_session(&missing).is_err());
    assert!(manager.remove_session(&missing).is_err());
    assert!(manager.respawn_session(&missing).is_err());
}

#[test]
fn remove_session_deletes_it() {
    let manager = new_manager();
    let id = manager.create_session(None, "default", None).unwrap();

    assert!(manager.remove_session(&id).is_ok());
    assert!(manager.get_session(&id).is_none());
    assert!(manager.list_sessions().is_empty());
}

#[test]
fn respawn_one_revives_most_recent_stopped_session() {
    let manager = new_manager();
    let id = manager
        .create_session(Some("to-respawn".to_string()), "default", None)
        .unwrap();
    assert!(manager.stop_session(&id).is_ok());

    assert!(manager.respawn_one_session().is_ok());
    assert!(manager.get_session(&id).is_none()); // old session replaced

    let sessions = manager.list_sessions();
    assert_eq!(sessions.len(), 1);
    assert_eq!(sessions[0].name.as_deref(), Some("to-respawn"));
    assert_eq!(sessions[0].status, SessionStatus::Idle);
}

#[test]
fn respawn_one_errors_when_nothing_stopped() {
    let manager = new_manager();
    manager.create_session(None, "default", None).unwrap(); // idle only
    assert!(manager.respawn_one_session().is_err());
}

#[test]
fn respawn_session_and_most_recent() {
    let manager = new_manager();
    let id1 = manager
        .create_session(Some("first".to_string()), "default", None)
        .unwrap();
    let _id2 = manager
        .create_session(Some("second".to_string()), "default", None)
        .unwrap();

    // Respawn by explicit id replaces the old session.
    assert!(manager.respawn_session(&id1).is_ok());
    assert!(manager.get_session(&id1).is_none());
    assert_eq!(manager.list_sessions().len(), 2);

    // CLI composition: respawn the most recently accessed idle/active session.
    let most_recent = manager.get_most_recent_session().unwrap();
    assert!(manager.respawn_session(&most_recent.id).is_ok());
    assert_eq!(manager.list_sessions().len(), 2);
}
