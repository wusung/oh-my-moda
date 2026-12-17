//! Unit tests for `ommd agents` (REQ-104 FR-104-01).

use super::*;
use crate::commands::background::BackgroundSessionStore;
use tempfile::TempDir;

#[test]
fn list_is_empty_when_no_sessions() {
    let dir = TempDir::new().expect("temp dir");
    let store = BackgroundSessionStore::new(dir.path().to_path_buf());
    assert!(store.list().is_empty());
}

#[test]
fn run_does_not_panic() {
    run();
}
