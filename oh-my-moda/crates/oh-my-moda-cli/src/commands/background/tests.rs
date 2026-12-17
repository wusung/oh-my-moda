//! Unit tests for `BackgroundSessionStore` (REQ-062 / REQ-104).
//! Runs against a temporary directory; the real ~/.moda/background-sessions is untouched.

use super::*;
use tempfile::TempDir;

fn temp_store() -> BackgroundSessionStore {
    let dir = TempDir::new().expect("temp dir");
    BackgroundSessionStore::new(dir.path().to_path_buf())
}

#[test]
fn list_is_empty_when_dir_missing() {
    let nonexistent = TempDir::new().expect("temp dir").path().join("does-not-exist");
    let store = BackgroundSessionStore::new(nonexistent);
    assert!(store.list().is_empty());
}

#[test]
fn create_and_list_roundtrip() {
    let store = temp_store();
    let short = store
        .create(Some("s1".to_string()), Some("/tmp".to_string()), "default")
        .unwrap();
    let sessions = store.list();
    assert_eq!(sessions.len(), 1);
    assert_eq!(sessions[0].short_id, short);
    assert_eq!(sessions[0].name.as_deref(), Some("s1"));
    assert_eq!(sessions[0].status, "running");
    assert_eq!(sessions[0].cwd.as_deref(), Some("/tmp"));
    assert_eq!(sessions[0].agent_type, "default");
}

#[test]
fn find_resolves_short_id_uuid_and_name() {
    let store = temp_store();
    let short = store.create(Some("alpha".to_string()), None, "default").unwrap();
    assert!(store.find(&short).is_some());
    let rec = store.find(&short).unwrap();
    assert!(store.find(&rec.id).is_some());
    assert!(store.find("ALP").is_some());
    assert!(store.find("nope").is_none());
}

#[test]
fn set_status_then_remove_only_when_stopped() {
    let store = temp_store();
    let short = store.create(Some("s".to_string()), None, "default").unwrap();
    assert!(store.remove(&short).is_err());
    assert!(store.set_status(&short, "stopped").is_ok());
    assert!(store.remove(&short).is_ok());
    assert!(store.find(&short).is_none());
}

#[test]
fn respawn_latest_first() {
    let store = temp_store();
    let _old = store.create(Some("old".to_string()), None, "default").unwrap();
    let new = store.create(Some("new".to_string()), None, "default").unwrap();
    let sessions = store.list();
    assert_eq!(sessions.len(), 2);
    assert_eq!(sessions[0].short_id, new); // newest first
    assert_eq!(sessions[1].short_id, _old);
}
