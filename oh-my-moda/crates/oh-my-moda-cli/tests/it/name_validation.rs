//! SA-056 redo: NFR-056-02 (`--name` validation) and FR-056-04 (remote-control
//! session name resolution) integration tests.
//!
//! `--name` must be rejected before any session-store write:
//!   empty/whitespace or >300 chars -> exit 2, no store file created.
//! 300 chars exactly -> accepted.

use std::fs;
use std::path::Path;

use assert_cmd::Command;
use predicates::prelude::*;
use crate::common;

fn ommd(sessions_dir: &Path) -> Command {
    let mut cmd = Command::cargo_bin("ommd").unwrap();
    cmd.env("OMMD_SESSIONS_DIR", sessions_dir);
    // Route the --print model call at a local mock (never the real endpoint)
    // so the test passes with no ambient credentials.
    common::with_mock_env(&mut cmd);
    // D-064: no implicit default model any more; pin one explicitly.
    cmd.env("OMMD_MODEL", "moda");
    cmd
}

fn store_file_count(dir: &Path) -> usize {
    fs::read_dir(dir).map(|d| d.count()).unwrap_or(0)
}

// NFR-056-02: empty --name is rejected with exit 2 and nothing is written to the store.
#[test]
fn name_empty_rejected_exit_2_no_store_write() {
    let dir = tempfile::tempdir().unwrap();
    let uuid = "123e4567-e89b-12d3-a456-426655440100";

    ommd(dir.path())
        .args(["--name", "", "--session-id", uuid, "--print", "x"])
        .assert()
        .code(2)
        .stderr(predicate::str::contains("--name"));

    assert_eq!(
        store_file_count(dir.path()),
        0,
        "store must not be written for invalid --name"
    );
}

// NFR-056-02: whitespace-only --name is rejected the same way.
#[test]
fn name_whitespace_rejected_exit_2_no_store_write() {
    let dir = tempfile::tempdir().unwrap();
    let uuid = "123e4567-e89b-12d3-a456-426655440101";

    ommd(dir.path())
        .args(["--name", "   ", "--session-id", uuid, "--print", "x"])
        .assert()
        .code(2)
        .stderr(predicate::str::contains("--name"));

    assert_eq!(store_file_count(dir.path()), 0);
}

// NFR-056-02: 301-char --name is rejected with exit 2 and an error message
// containing the actual length and the limit; nothing is written to the store.
#[test]
fn name_too_long_rejected_exit_2_no_store_write() {
    let dir = tempfile::tempdir().unwrap();
    let uuid = "123e4567-e89b-12d3-a456-426655440102";
    let long_name = "a".repeat(301);

    ommd(dir.path())
        .args(["--name", &long_name, "--session-id", uuid, "--print", "x"])
        .assert()
        .code(2)
        .stderr(predicate::str::contains("301"))
        .stderr(predicate::str::contains("300"));

    assert_eq!(store_file_count(dir.path()), 0);
}

// NFR-056-02: exactly 300 chars is accepted and persisted.
#[test]
fn name_300_chars_accepted() {
    let dir = tempfile::tempdir().unwrap();
    let uuid = "123e4567-e89b-12d3-a456-426655440103";
    let name = "b".repeat(300);

    ommd(dir.path())
        .args(["--name", &name, "--session-id", uuid, "--print", "x"])
        .assert()
        .success();

    let raw = fs::read_to_string(dir.path().join(format!("{}.json", uuid))).unwrap();
    assert!(
        raw.contains(&name),
        "store should contain the 300-char name"
    );
}
