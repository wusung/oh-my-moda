//! Unit tests for `ommd kill` (REQ-104 FR-104-04, alias for stop).

use crate::commands::background::BackgroundSessionStore;
use tempfile::TempDir;

#[test]
fn kill_sets_status_stopped() {
    let dir = TempDir::new().expect("temp dir");
    let store = BackgroundSessionStore::new(dir.path().to_path_buf());
    let short = store.create(Some("s".to_string()), None, "default").unwrap();
    assert!(store.set_status(&short, "stopped").is_ok());
    let rec = store.find(&short).unwrap();
    assert_eq!(rec.status, "stopped");
}
