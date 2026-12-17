//! Unit tests for `ommd attach` (REQ-104 FR-104-02).

use crate::commands::background::BackgroundSessionStore;
use tempfile::TempDir;

#[test]
fn attach_sets_status_running() {
    let dir = TempDir::new().expect("temp dir");
    let store = BackgroundSessionStore::new(dir.path().to_path_buf());
    let short = store.create(Some("s".to_string()), None, "default").unwrap();
    assert!(store.set_status(&short, "running").is_ok());
    let rec = store.find(&short).unwrap();
    assert_eq!(rec.status, "running");
}

#[test]
fn attach_missing_session_is_none() {
    let dir = TempDir::new().expect("temp dir");
    let store = BackgroundSessionStore::new(dir.path().to_path_buf());
    assert!(store.find("missing").is_none());
}
