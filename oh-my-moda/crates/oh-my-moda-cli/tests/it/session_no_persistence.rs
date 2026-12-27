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

fn session_files(dir: &Path) -> Vec<std::path::PathBuf> {
    fs::read_dir(dir)
        .map(|rd| {
            rd.filter_map(|e| e.ok())
                .map(|e| e.path())
                .filter(|p| p.extension().and_then(|e| e.to_str()) == Some("json"))
                .collect()
        })
        .unwrap_or_default()
}

// AC-042-01: `ommd --no-session-persistence --session-id <uuid> --print "test"`
// must not leave a session file in the sessions directory.
#[test]
fn ac_042_01_no_session_file_is_written() {
    let dir = tempfile::tempdir().unwrap();
    let uuid = "123e4567-e89b-12d3-a456-426655440010";

    ommd(dir.path())
        .args([
            "--no-session-persistence",
            "--session-id",
            uuid,
            "--print",
            "test",
        ])
        .assert()
        .success()
        .stdout(predicate::str::contains("test"));

    assert!(
        session_files(dir.path()).is_empty(),
        "no session file should be written when --no-session-persistence is set"
    );
}

// AC-042-01 (flag without --session-id): nothing is persisted either.
#[test]
fn ac_042_01_flag_without_session_id_persists_nothing() {
    let dir = tempfile::tempdir().unwrap();

    ommd(dir.path())
        .args(["--no-session-persistence", "--print", "test"])
        .assert()
        .success()
        .stdout(predicate::str::contains("test"));

    assert!(session_files(dir.path()).is_empty());
}

// AC-042-02: a session created under --no-session-persistence cannot be
// resumed; a later run with the same --session-id must create a fresh session
// (report "(created)", runs == 1) instead of loading the previous one.
#[test]
fn ac_042_02_previous_session_cannot_be_resumed() {
    let dir = tempfile::tempdir().unwrap();
    let uuid = "123e4567-e89b-12d3-a456-426655440011";

    ommd(dir.path())
        .args([
            "--no-session-persistence",
            "--session-id",
            uuid,
            "--print",
            "first",
        ])
        .assert()
        .success();

    // Without the flag, resuming with the same id must NOT find a stored record.
    ommd(dir.path())
        .args(["--session-id", uuid, "--print", "second"])
        .assert()
        .success()
        .stderr(predicate::str::contains("(created)"));

    let raw = fs::read_to_string(dir.path().join(format!("{}.json", uuid))).unwrap();
    assert!(
        raw.contains("\"runs\": 1"),
        "record must be fresh, got: {}",
        raw
    );
}

// AC-042-03: two consecutive --no-session-persistence runs with the same
// session id neither see nor create each other's state.
#[test]
fn ac_042_03_two_runs_do_not_share_state() {
    let dir = tempfile::tempdir().unwrap();
    let uuid = "123e4567-e89b-12d3-a456-426655440012";

    for text in ["first", "second"] {
        ommd(dir.path())
            .args([
                "--no-session-persistence",
                "--session-id",
                uuid,
                "--print",
                text,
            ])
            .assert()
            .success()
            .stdout(predicate::str::contains(text));
    }

    assert!(
        session_files(dir.path()).is_empty(),
        "no session file should exist after two ephemeral runs"
    );
}

// NFR-042-03: without the flag, existing behavior is unchanged (covered by
// tests/session_id.rs; here we assert the flag's stderr notice does NOT
// appear and the record IS written).
#[test]
fn nfr_042_03_default_behavior_unchanged() {
    let dir = tempfile::tempdir().unwrap();
    let uuid = "123e4567-e89b-12d3-a456-426655440013";

    ommd(dir.path())
        .args(["--session-id", uuid, "--print", "hello"])
        .assert()
        .success()
        .stderr(predicate::str::contains("(created)"))
        .stderr(predicate::str::contains("no-session-persistence").not());

    assert!(dir.path().join(format!("{}.json", uuid)).exists());
}
