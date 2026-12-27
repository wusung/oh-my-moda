use assert_cmd::Command;
use predicates::prelude::*;
use std::fs;
use std::path::Path;
use crate::common;

fn ommd(sessions_dir: &Path) -> Command {
    let mut cmd = Command::cargo_bin("ommd").unwrap();
    cmd.env("OMMD_SESSIONS_DIR", sessions_dir);
    common::with_mock_env(&mut cmd);
    cmd.env("OMMD_MODEL", "moda");
    cmd
}

// AC-042-01: given an existing (previously used) valid session id,
// `ommd --session-id <uuid> --print "test"` loads that session and prints the output.
#[test]
fn ac_042_01_existing_session_is_loaded() {
    let dir = tempfile::tempdir().unwrap();
    let uuid = "123e4567-e89b-12d3-a456-426655440000";

    // First run creates the session (AC-042-02 behaviour).
    ommd(dir.path())
        .args(["--session-id", uuid, "--print", "first"])
        .assert()
        .success()
        .stdout(predicate::str::contains("first"));

    // Second run must find and reuse the existing session record.
    ommd(dir.path())
        .args(["--session-id", uuid, "--print", "test"])
        .assert()
        .success()
        .stdout(predicate::str::contains("test"))
        .stderr(predicate::str::contains("(loaded)"));

    let raw = fs::read_to_string(dir.path().join(format!("{}.json", uuid))).unwrap();
    assert!(
        raw.contains("\"runs\": 2"),
        "runs counter should be 2, got: {}",
        raw
    );
}

// AC-042-02: a syntactically valid but nonexistent UUID creates a new session with that id.
#[test]
fn ac_042_02_nonexistent_uuid_creates_session() {
    let dir = tempfile::tempdir().unwrap();
    let uuid = "123e4567-e89b-12d3-a456-426655440001";

    ommd(dir.path())
        .args(["--session-id", uuid, "--print", "hello"])
        .assert()
        .success()
        .stdout(predicate::str::contains("hello"))
        .stderr(predicate::str::contains("(created)"));

    let record = dir.path().join(format!("{}.json", uuid));
    assert!(
        record.exists(),
        "session file should be created at {:?}",
        record
    );
    let raw = fs::read_to_string(&record).unwrap();
    assert!(raw.contains(uuid));
}

// AC-042-03: a value that is not a UUID is rejected with a validation error.
#[test]
fn ac_042_03_invalid_uuid_is_rejected() {
    let dir = tempfile::tempdir().unwrap();

    ommd(dir.path())
        .args(["--session-id", "not-a-uuid", "--print", "test"])
        .assert()
        .code(2)
        .stderr(predicate::str::contains("UUID"));

    assert!(
        fs::read_dir(dir.path())
            .map(|mut d| d.next().is_none())
            .unwrap_or(true)
    );
}
