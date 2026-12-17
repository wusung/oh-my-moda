//! Unit tests for `ommd respawn` (REQ-104 FR-104-06).

use crate::commands::background::BackgroundSessionStore;
use tempfile::TempDir;

#[test]
fn respawn_marks_session_running() {
    let dir = TempDir::new().expect("temp dir");
    let store = BackgroundSessionStore::new(dir.path().to_path_buf());
    let short = store.create(Some("s".to_string()), None, "default").unwrap();
    assert!(store.set_status(&short, "running").is_ok());
    let rec = store.find(&short).unwrap();
    assert_eq!(rec.status, "running");
}

#[test]
fn respawn_latest_first() {
    let dir = TempDir::new().expect("temp dir");
    let store = BackgroundSessionStore::new(dir.path().to_path_buf());
    let _old = store.create(Some("old".to_string()), None, "default").unwrap();
    let new = store.create(Some("new".to_string()), None, "default").unwrap();
    let sessions = store.list();
    assert_eq!(sessions[0].short_id, new); // newest first: omitted id respawns it
}
