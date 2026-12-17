//! Unit tests for `ommd rm` (REQ-104 FR-104-05).

use crate::commands::background::BackgroundSessionStore;
use tempfile::TempDir;

#[test]
fn rm_refuses_running_session() {
    let dir = TempDir::new().expect("temp dir");
    let store = BackgroundSessionStore::new(dir.path().to_path_buf());
    let short = store.create(Some("s".to_string()), None, "default").unwrap();
    assert!(store.remove(&short).is_err());
}

#[test]
fn rm_removes_stopped_session() {
    let dir = TempDir::new().expect("temp dir");
    let store = BackgroundSessionStore::new(dir.path().to_path_buf());
    let short = store.create(Some("s".to_string()), None, "default").unwrap();
    assert!(store.set_status(&short, "stopped").is_ok());
    assert!(store.remove(&short).is_ok());
    assert!(store.find(&short).is_none());
}
